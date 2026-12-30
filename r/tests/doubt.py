"""Mutation outcomes, paired original replay, real companion C and bounded large-heap laws."""
import os
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER = HERE.parent / "laser.py"

FOREIGN = """extern fn unavailable() -> u8
fn value(x: u8) -> u8:
	if x == 0: return x
	return unavailable()
law zero(): assert value(0) == 0
law foreign(): assert value(1) == 0
"""

# @ref LLP 0068.036.001#research-and-revised-design — bounded inputs include the actual end, not a smaller substitute.
MEMORY = """record Store: bytes: u8[0x900100000]
fn write_byte(edit s: Store, index: u64, value: u8): s.bytes[index] = value
fn offset(i: u8) -> u64:
	let offsets: u64[7] = [0, 4095, 4096, 0xffff_fffe, 0xffff_ffff, 0x100000000, 0x9000fffff]
	return offsets[i % 7]
law boundaries(edit s: Store):
	for i in 0..<7:
		let index = offset(u8(i))
		write_byte(edit s, index, 1)
		assert s.bytes[index] == 1
law high_end_witness(edit s: Store):
	write_byte(edit s, offset(6), 1)
	assert s.bytes[0x9000fffff] == 0
law bad_index(edit s: Store): write_byte(edit s, 0x900100000, 1)
"""


def run(folder, *args):
    return sp.run([sys.executable, "-B", LASER, *map(str, args)], capture_output=True, text=True,
                  env={**os.environ, "LASER_CACHE": str(folder / "cache")}, timeout=40)


def trial(folder, name, text, law, want=0, contains=(), command="doubt", jobs=1):
    path = folder / (name + ".lsr")
    path.write_text(text)
    args = [command, path, *([law] if isinstance(law, str) else law), "--seconds", "0.02", "--seed", "0", "--jobs", str(jobs)]
    if command == "doubt": args += ["--in", name]
    result = run(folder, *args)
    output = result.stdout + result.stderr
    assert result.returncode == want, (name, result.returncode, output)
    assert all(x in output for x in contains), (name, contains, output)
    assert "Traceback" not in output, output
    return output



def native_trials(folder, name, selected, missing=False):
    sys.path.insert(0, str(HERE.parent))
    import laser
    from laws import source, whole
    from names import KINDS
    path = folder / (name + ".lsr")
    g = laser.program(path)
    g.doubt = set(g.files)
    laws = whole(g, selected)
    laser.check(g)
    text = source(g, laws)
    if missing:
        text = f"#define UNAVAILABLE_KIND {len(KINDS)}\n" + text + "\nu8 absent(void) { stops(UNAVAILABLE_KIND << 24); }\n"
    c, exe = folder / (name + ".trial.c"), folder / (name + ".trial")
    c.write_text(text)
    laser.compile_(["-O1", "-o", exe, c, *laser.objects(path), *laser.STACK])
    env = {k: v for k, v in os.environ.items() if k not in ("LASER_DOUBT_REPORT_FD", "LASER_DOUBT_TOKEN")}
    result = sp.run([exe, "0.02", "0", *map(str, range(1, len(g.planted) + 1))], capture_output=True, text=True, env=env, timeout=15)
    assert result.returncode == 0, (result.returncode, result.stdout, result.stderr)
    return g, {k: (v, u, r, b) for k, v, u, r, b in (map(int, row.split()) for row in result.stdout.splitlines())}


def main():
    with tempfile.TemporaryDirectory() as d:
        folder = Path(d)
        os.environ["LASER_CACHE"] = str(folder / "cache")
        simple = "fn clamp(x: u8) -> u8:\n\tif x > 10: return 10\n\treturn x\n"
        out = trial(folder, "noticed", simple + "law bound(x: u8): assert clamp(x) <= 10\n", "bound", contains=("small mistakes are noticed", "Mutation trials:"))
        assert re.search(r"[1-9]\d* of \d+ small mistakes", out), out
        trial(folder, "ignored", simple + "law ignored(x: u8): let y = clamp(x)\n", "ignored", contains=("No law notices:", "surviving"))
        trial(folder, "unvisited", simple + "law early(): return\n", "early", contains=("Nothing gets here:", "0 reached"))
        trial(folder, "foreign", FOREIGN, "zero", 2, ("Unsupported foreign call", "0 of 2", "1 unsupported", "1 stopping placeholders"))
        trial(folder, "foreign", FOREIGN, "foreign", 2, ("nobody has it here", "nothing was planted yet"))
        # Real implementations are preferred to stopping placeholders.
        (folder / "foreign.c").write_text("#include <stdint.h>\nuint8_t unavailable(void) { return 0; }\n")
        out = trial(folder, "foreign", FOREIGN, "zero", contains=("0 unsupported",))
        assert "Unsupported foreign call" not in out, out
        (folder / "foreign.c").write_text('#include <stdint.h>\n#include <stdio.h>\nuint8_t unavailable(void) { puts("! unrelated diagnostic"); return 0; }\n')
        trial(folder, "foreign", FOREIGN, "zero", contains=("0 unsupported",))
        out = trial(folder, "foreign", FOREIGN + "law noisy_false(): assert value(1) == 1\n", "noisy_false", 2, ("the assert is false", "Native output:", "unrelated diagnostic"))
        assert "incomplete or invalid mutation results" not in out, out
        for body, why in (("exit(7);", "execution failed (exit 7)"),
                          ("exit(0);", "incomplete or invalid mutation results"),
                          ('puts("1 2\\n2 2"); exit(0);', "incomplete or invalid mutation results"),
                          ("this is not C;", "doubt could not compile")):
            (folder / "foreign.c").write_text("#include <stdint.h>\n#include <stdlib.h>\n#include <stdio.h>\nuint8_t unavailable(void) { " + body + " }\n")
            out = trial(folder, "foreign", FOREIGN, "foreign", 2, (why,))
            assert "small mistakes are noticed" not in out, out
        # Even a correctly terminated report may only contain this worker's assigned IDs.
        (folder / "foreign.c").write_text('#include <stdio.h>\n#include <stdint.h>\n#include <stdlib.h>\nuint8_t unavailable(void) { FILE *f = fdopen(atoi(getenv("LASER_DOUBT_REPORT_FD")), "w"); fprintf(f, "2 2 0 0 0\\nDONE %s\\n", getenv("LASER_DOUBT_TOKEN")); fflush(f); exit(0); }\n')
        trial(folder, "foreign", FOREIGN, "foreign", 2, ("incomplete or invalid mutation results",), jobs=2)
        (folder / "foreign.c").unlink()
        malformed = "record Window: first, last: u8\nfn width(w: Window) -> u8:\n\tneeds w.first <= w.last\n\treturn w.last - w.first\nlaw malformed(first: u8): let n = width(Window(first:, last: 0))\n"
        trial(folder, "malformed", simple + malformed, "malformed", 2, ("called without what it needs",))
        mixed = "extern fn absent() -> u8\nfn choose(x: u8) -> u8:\n\tif x < 2: return 0\n\tif x == 0: return absent()\n\treturn 1\nlaw unavailable_first(): assert choose(0) == 0\nlaw noticed_later(): assert choose(1) == 0\n"
        out = trial(folder, "mixed", mixed, ["unavailable_first", "noticed_later"], 2, ("Unsupported foreign call",))
        assert re.search(r"[1-9]\d* of \d+ small mistakes", out), out
        model, result = native_trials(folder, "mixed", ["unavailable_first", "noticed_later"], missing=True)
        assert any(v == 2 and u for v, u, r, b in result.values()), result
        drift = "extern fn first() -> bool\nfn conditional(x: u8) -> u8:\n\tif first():\n\t\tif x > 10: return 10\n\treturn 0\nlaw replay(): assert conditional(0) == 0\n"
        (folder / "drift.c").write_text("#include <stdbool.h>\nbool first(void) { static unsigned n; return n++ == 0; }\n")
        trial(folder, "drift", drift, "replay", 2, ("Discovery could not be replayed", "unreplayable"))
        model, result = native_trials(folder, "drift", ["replay"])
        assert any(v == 0 and r for v, u, r, b in result.values()), result
        typed = "fn cap(x: T) -> T:\n\tif x > 10: return 10\n\treturn x\nlaw typed(x: u8, y: u16):\n\tassert cap(x) <= 10\n\tlet z = cap(y)\n"
        typed_out = trial(folder, "typed", typed, "typed", contains=("No law notices:",))
        assert "of 6 small mistakes" in typed_out, typed_out
        assert "cap[u16], occurrence 1" in typed_out and "cap[u8], occurrence 1" in typed_out, typed_out
        trial(folder, "empty", "law false_law(): assert false\n", "false_law", 2, ("no mutation trials ran",))
        trial(folder, "broken", simple + "law broken(): assert false\n", "broken", 2, ("nothing was planted yet", "the assert is false"))
        trial(folder, "slow", simple + "law slow():\n\twhile true: pass\n", "slow", 2, ("67 million steps", "nothing was planted yet"))
        choices = "fn consume(edit luck: Luck, x: u8):\n\tif x == 0: return\n\tfor i in 0..<65537: let draw = any(edit luck, 1)\nlaw choices(edit luck: Luck): consume(edit luck, 0)\n"
        out = trial(folder, "choices", choices, "choices", 2, ("choice-tape limit", "0 of"))
        finite = "fn finite(x: u8):\n\tif x == 0: return\n\tfor i in 0..<70000000: pass\nlaw budget(): finite(0)\n"
        trial(folder, "finite", finite, "budget", 2, ("step limit", "0 of"))
        calls = "fn walk(n: u32):\n\tif n == 0: return\n\twalk(n -% 1)\nlaw shallow(): walk(0)\n"
        trial(folder, "calls", calls, "shallow", 2, ("call-depth limit", "0 of"))
        # Blocking supplied C cannot return to a step counter. Reap only the exact
        # Popen workers the command launched, including both workers on timeout.
        pidfile = folder / "workers"
        body = '#include <stdint.h>\n#include <stdio.h>\n#include <unistd.h>\nuint8_t unavailable(void) { FILE *f = fopen("' + str(pidfile) + '", "a"); fprintf(f, "%d\\n", getpid()); fclose(f); for (;;) pause(); }\n'
        (folder / "foreign.c").write_text(body)
        out = trial(folder, "foreign", FOREIGN, "zero", 2, ("worker watchdog", "no mutation results"))
        assert "small mistakes are noticed" not in out, out
        pidfile.write_text("")
        trial(folder, "foreign", FOREIGN, "foreign", 2, ("worker watchdog",), jobs=2)
        pids = set(map(int, pidfile.read_text().splitlines()))
        assert len(pids) == 2, pids
        for pid in pids:
            try:
                os.kill(pid, 0)
                raise AssertionError(f"owned worker {pid} survived cleanup")
            except ProcessLookupError:
                pass
        # An error in one worker also cleans up a still-running owned peer.
        import laser
        from unittest.mock import patch
        pidfile.write_text("")
        body = '#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n#include <unistd.h>\nuint8_t unavailable(void) { if (atoi(getenv("TEST_WORKER_INDEX")) == 0) { while (access("' + str(pidfile) + '", F_OK) || !({ FILE *f = fopen("' + str(pidfile) + '", "r"); int c = fgetc(f); fclose(f); c != EOF; })) usleep(1000); exit(7); } FILE *f = fopen("' + str(pidfile) + '", "w"); fprintf(f, "%d\\n", getpid()); fclose(f); for (;;) pause(); }\n'
        (folder / "foreign.c").write_text(body)
        original_popen, worker_index, cores = laser.sp.Popen, 0, laser.AT_ONCE[0]
        def launching(args, **kwargs):
            nonlocal worker_index
            if Path(str(args[0])).name == "doubt":
                kwargs["env"] = {**kwargs["env"], "TEST_WORKER_INDEX": str(worker_index)}
                worker_index += 1
            return original_popen(args, **kwargs)
        try:
            laser.AT_ONCE[0] = 2
            with patch.object(laser.sp, "Popen", launching):
                try:
                    laser.doubt([folder / "foreign.lsr"], ["foreign"], ["foreign"], 0.02, 0)
                    raise AssertionError("native exit 7 became a successful trial")
                except laser.Mistakes as error:
                    assert "execution failed (exit 7)" in str(error), str(error)
        finally:
            laser.AT_ONCE[0] = cores
        for pid in map(int, pidfile.read_text().splitlines()):
            try:
                os.kill(pid, 0)
                raise AssertionError(f"owned peer {pid} survived another worker's error")
            except ProcessLookupError:
                pass
        (folder / "foreign.c").unlink()
        trial(folder, "memory", MEMORY, "boundaries", contains=("small mistakes are noticed", "0 unsupported"))
        trial(folder, "memory", MEMORY, "boundaries", command="ask", contains=("not found in",))
        trial(folder, "memory", MEMORY, "high_end_witness", 1, ("the assert is false",), command="ask")
        trial(folder, "memory", MEMORY, "bad_index", 1, ("there is no such element",), command="ask")
        # The native helper must see the original immediately before every mutant,
        # with the same generated x, including varied candidate tapes.
        paired = "record Box: bytes: u8[0x900100000]\nextern fn paired(x, cell: u8) -> bool\nfn same(edit h: Box, x: u8) -> u8:\n\th.bytes[0x9000fffff] = x\n\tif x > 10: return 10\n\treturn x\nlaw paired_input(edit h: Box, x: u8):\n\tassert paired(x, h.bytes[0x9000fffff])\n\tlet y = same(edit h, x)\n"
        (folder / "paired.lsr").write_text(paired)
        sys.path.insert(0, str(HERE.parent))
        import laser
        from laws import source, whole
        g = laser.program(folder / "paired.lsr")
        g.doubt = set(g.files)
        laws = whole(g, ["paired_input"])
        laser.check(g)
        corner = folder / "corner.lsr"
        corner.write_text(FOREIGN + "extern fn another() -> u8\nfn extra() -> u8: return another()\n")
        model = laser.program(corner)
        text = source(model, whole(model, ["zero"]))
        for name in ("unavailable", "another"):
            text = laser.stood_in(model, text, "undefined symbol: " + name)
            assert text
        indices = [int(n) >> 24 for n in re.findall(r"(?:unavailable|another)\([^)]*\) \{ stops\((\d+)\)", text)]
        table = re.search(r"\bkinds\[\] = \{(.*?)\}", text, re.S)
        expected = len(re.findall(r'"[^"]*"', table[1])) - ("nobody has it here" in table[1])
        assert indices == [expected, expected], indices
        native = source(g, laws)
        native += "\nbool paired(u8 x, u8 cell) { static u8 saved, before; if (!planted) { saved = x; before = cell; return 1; } if (saved != x || before != cell) exit(7); return 1; }\n"
        c, exe = folder / "paired.c", folder / "paired"
        c.write_text(native)
        laser.compile_(["-O1", "-o", exe, c, *laser.STACK])
        result = sp.run([exe, "0.02", "0", *map(str, range(1, len(g.planted) + 1))], capture_output=True, text=True, timeout=10)
        assert result.returncode == 0, (result.returncode, result.stdout)
        assert result.stdout.strip() and all(line.endswith(" 1 0 0 0") for line in result.stdout.splitlines()), result.stdout
    print("doubt: explicit outcomes, real C, paired inputs and 36 GiB plus 1 MiB boundaries passed")


if __name__ == "__main__": main()
