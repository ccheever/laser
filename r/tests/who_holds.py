"""Who holds what: the programs of who_holds.txt with their messages, and what the commands make of them. python3 -B tests/who_holds.py [NUMBER…]"""
import os
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent / "laser.py"
LOST = "use cage\nfn lost(edit m: Cage) -> u32:\n\tlet t = m.made()\n\tlet x = m.run(0)\n\treturn m.part(t, 0)\n"
FREE = """extern fn run(x: u32) -> u32{}
fn part(t: u32) -> u32: return t + 1     // what each part holds is a number
fn lost(edit xs: u32[]) -> u32:          // this holds nothing
	let t = run(1)
	xs[0] = run(2)
	return part(t)
pub fn go(edit xs: u32[]) -> u32: return lost(edit xs) if xs.len > 0 else 0
"""                                                         # none of its functions holds anything, so it has nothing to do with all this
NEEDLESS = """extern fn look(edit m: Cage, r: u32): quiet
extern fn goes(edit m: Cage, r: u32, x: u64) -> u64: holds r, takes x
extern fn sends(edit m: Cage, x: u64) -> u64: takes x
fn some(edit m: Cage) -> u32:
	let t = m.made()
	let a = m.part(t, 1) held by t
	let b = m.part(t, 2) held by t
	m.look(b)
	with m.hold(mark(t)):
		let plain n = m.part(t, 4)
		let plain k = m.part(t, 5) + n
		let x = m.goes(t, 0)
		let y = m.sends(mark(m.made()))
		return m.part(a, 0) + k
fn first(m: Cage, t: u32) -> u32: return m.part(t, 0) held by t
"""                                                         # some of these words answer no question
WELL = LOST.replace("\tlet x = m.run(0)\n", "\twith m.hold(mark(t)):\n\t\tlet x = m.run(0)\n")


def main(only):
    head, *programs = (HERE / "who_holds.txt").read_text().split("--------\n")
    bad = []
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        (d / "cage.lsrr").write_text(head.split("\n\n", 1)[1])
        main_, out = d / "main.lsrr", d / "out.c"

        def does(what, *more, text=None):
            if text:
                main_.write_text(text)
            p = sp.run([sys.executable, "-B", TOOL, what, main_, *more], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(d / "kept")})
            return p.returncode, p.stdout, p.stderr

        def want(what, is_so, got):
            if not is_so:
                bad.append(f"{what}: {got}")
        for i, t in enumerate(programs, 1):
            if only and i not in only:
                continue
            ways = [[], []]
            for way in ways:                                # the second time it is only remembered
                code, _, err = does("build", "-o", out, text="use cage\n" + t)
                way += [code, err, out.exists()]
                out.unlink(missing_ok=True)
            want(f"program {i}, for the second time", ways[0] == ways[1], ways)
            told, wants = [x.split(": ", 1) for x in ways[0][1].splitlines()], {}
            for n, line in enumerate(t.splitlines(), 2):
                if "//! " in line:
                    wants[f"main.lsrr:{n}"] = line.split("//! ")[1].split("|")
            for at, texts in wants.items():
                for x in texts:
                    want(f"program {i}, {at}, `{x}`", any(a == at and x in b for a, b in told), told)
            for a, b in told:
                want(f"program {i}, more than was to be told", any(x in b for x in wants.get(a, ())), (a, b))
            want(f"program {i}, code and what is left", ways[0][0] == (2 if wants else 0) and ways[0][2] == (not wants), ways[0])
        if not only:
            for what in "build", "check", "stops", "run":
                code, _, err = does(what, *(("-o", out) if what == "build" else ()), text=LOST + "pub fn main() -> i32: return 0\n" * (what == "run"))
                want(what, code == 2 and "main.lsrr:5: `t` is given to part" in err, (code, err))
            code, _, err = does("build", "-o", out, text=WELL)
            want("the same with a block", code == 0 and not err and out.exists(), (code, err))
            c = out.read_text()
            code, _, err = does("build", "-o", out, text=WELL.replace("let t = m.made()", "let plain t = m.made()").replace("mark(t)", "0"))
            want("a number", code == 0 and not err, (code, err))
            for text in "held elsewhere\n" + WELL, "held nobody\n" + WELL:        # nothing that is only said is in what comes out
                code, _, err = does("build", "-o", out, text=text)
                same = "\n".join(x for x in out.read_text().splitlines()) if code == 0 else ""
                want(text.split("\n")[0], code == (2 if "nobody" in text else 0) and (code or len(same) == len(c.rstrip("\n"))), (code, err))
            for of_c in "", ": holds x", ": quiet":
                code, _, err = does("build", "-o", out, text=FREE.replace("{}", of_c))
                want(f"a program where nobody holds anything, `{of_c}`", code == 0 and not err, (code, err))
            code = [does("build", "-o", out, text="use cage\n" + programs[10].split("pub fn after")[0] + more)[0] for more in ("fn two() -> u32: return 2\n", "fn two() -> u32: return 3\n")]
            want("`held x` in one function, and another one changes", code == [0, 0], code)
            code, said, _ = does("held", text="use cage\n" + programs[2])
            code, more, err = does("build", "-o", out, text="use cage\n" + NEEDLESS)
            want("a program with more words than it needs", code == 0 and not err, err)
            code, more, _ = does("held")
            want("words that nobody needs", re.findall(r"^  main\.lsrr:(\d+): `(.*?)` in ", more.split("Without these words")[-1], re.M) == [("3", "holds r"), ("3", "takes x"), ("8", "b held by t"), ("11", "plain n"), ("16", "… held by t")], more)
            want("held", code == 0 and "main.lsrr:8: let y = m.part(t, 2) held by t" in said and "cage.lsrr:" in said and "extern fn made(edit m: Cage) -> u32: quiet" in said, (code, said))
            lots = "use cage\n" + "".join(LOST.split("\n", 1)[1].replace("lost", f"lost{i}") for i in range(30))
            code, _, err = does("build", "-o", out, text=lots)
            want("many", len(err.splitlines()) == 26 and "main.lsrr: and 5 more like these" in err, (code, err[-600:]))
            code, _, err = does("build", "-o", out, text=lots.replace("use cage\n", "use cage\nextern fn foreign(edit m: Cage) -> u32\nextern fn unknown(edit m: Cage) -> u32\nfn both(edit m: Cage) -> bool: return m.foreign() == 0 and m.unknown() == 0\n").replace("m.run(0)", "m.both()", 20).replace("m.run(0)", "m.foreign()", 5))
            want("many that hang on C", len(err.splitlines()) == 27 and err.startswith("main.lsrr:2: 30 places may need something held, and most of that can hang on what C does. Nobody has said of these if they can collect, "
                 "and so many places ask: foreign 25, unknown 20. Look there first, and put `: quiet` behind the line of each that never does"), (code, err[:600]))
            code, _, err = does("build", "-o", out, text=lots.replace("use cage\n", "use cage\nextern fn foreign(edit m: Cage) -> u32\n").replace("m.run(0)", "m.strange(0)", 20).replace("m.run(0)", "m.foreign()", 5))
            want("many that hang on C of another file", err.startswith("main.lsrr:2: 30 places") and "so many places ask: foreign 5; in cage.lsrr strange 20. Look there first" in err, (code, err[:600]))
            os.environ["LASER_CACHE"] = str(d / "kept")
            sys.path[:0] = [str(HERE.parent)]
            import held
            held.found = lambda path: {}[path.name]             # a mistake in the check itself says what it is
            main_.write_text(LOST + "// another one\n")
            got = held.Looking(main_).end()
            want("a mistake in the tool", len(got) == 1 and "ended without an answer (KeyError: 'main.lsrr', <lambda> who_holds.py:" in got[0], got)
    print("\n".join(bad) or f"{len(only or programs)} programs say who holds what as they should")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main([int(x) for x in sys.argv[1:]]))
