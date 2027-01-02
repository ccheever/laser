"""The report explains calls. The builder owns its restrictions. LLP 0068.022.000 and .001."""
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from types import SimpleNamespace

R = Path(__file__).resolve().parents[1]
KERNEL = R.parent / "one/raw/kernel.lsr"
NONE = ("--allow", "none")
CLEAN = """pub fn parse(x: u32) -> u32: return x +% 1
"""
CALLS = """extern fn send(x: u32)
fn quiet(x: u32) -> u32: return x
fn unused(x: u32):
	send(x)
fn grow(edit xs: u32[+], n: u32):
	xs.add(n)
pub fn salt() -> u64: return secret()
pub fn f(n: u32):
	if n == 0: send(n)
	else: g(n - 1)
fn g(n: u32): f(n)
"""


def laser(*args, fails=False):
    done = subprocess.run([sys.executable, "-B", R / "laser.py", *args], capture_output=True, text=True, timeout=60)
    out = done.stdout + done.stderr
    assert done.returncode == (2 if fails else 0) and "Traceback" not in out, (args, out)
    return out


def inspect(tmp):
    calls = tmp / "calls.lsr"
    calls.write_text(CALLS)
    out = laser("effects", calls)
    for label in ("quiet (calls.lsr:2)", "no boundary seen", "unused -> extern send", "grow -> allocation",
                  "grow -> release free", "salt -> system randomness", "g -> f -> extern send", "f -> failed check",
                  "Native inspection object", "undefined symbols"):
        assert label in out, out
    assert "unused (" not in laser("effects", calls, "f")
    assert "no concrete function" in laser("effects", calls, "missing", fails=True)
    calls.write_text("".join(f"extern fn event{i}()\n" for i in range(8))
                     + "pub fn entry():\n" + "".join(f"\tevent{i}()\n" for i in range(8)))
    assert laser("effects", calls, "entry").count(" -> extern event") == 8
    out = laser("effects", KERNEL, "interrupted")
    for label in ("Public argument checks excluded", "device model Gate", "device model Timer", "tick -> again -> raw set_due", "no host object comparison"):
        assert label in out, out


def lowering(tmp):
    sys.path.insert(0, str(R))
    import effects
    import laser as compiler
    from leads import Leads

    # A globally visible entry has no file in its key. Its private callees do.
    unit = """extern void send(unsigned);
static void helper(unsigned x) { send(x); }
void entry(unsigned x) { helper(x); }"""
    graph = Leads(SimpleNamespace(raw={}, fns=lambda *_: []), unit, compiler.CLANG[1:])
    graph.externs["send"] = "send"
    entry, helper = graph.start("entry"), graph.start("helper")
    assert effects.paths(graph, entry, {entry: "entry", helper: "helper"}, {}) == {"extern send": "entry -> helper"}

    # The caller names no entropy operation. Exercise both the imported source and the generated helper.
    source = tmp / "identity.lsr"
    source.write_text("""use pool
pub fn generate(x: u32) -> u64:
	var values: Pool[u32]
	let id = values.insert(x)
	return id.mark
""")
    assert "unique() uses system randomness" in laser("build", source, *NONE, "-o", tmp / "identity.o", fails=True)
    g = compiler.ready(source)
    compiler.library(g)
    compiler.check(g)
    assert effects.uses_entropy(g)
    assert "generate -> insert[u32] -> system randomness" in laser("effects", source, "generate")


def whole(tmp):
    source, out = tmp / "user.lsr", tmp / "result.o"
    source.write_text(CLEAN)
    laser("build", source, "--whole", "-o", tmp / "normal.c")
    laser("build", source, *NONE, "-o", tmp / "checked.c")
    # The fresh lowering leaves coverage markers in the C. The native runtime defines them away.
    normalized = [re.sub(r"^ +HIT\(\d+\);\n", "", (tmp / name).read_text(), flags=re.M) for name in ("normal.c", "checked.c")]
    assert normalized[0] == normalized[1]
    for ext in (".o", ".dylib" if sys.platform == "darwin" else ".so"):
        laser("build", source, *NONE, "-o", out.with_suffix(ext))
        assert out.with_suffix(ext).stat().st_size
    if sys.platform == "darwin":
        # Loading the library by path with ctypes would miss a stale install name.
        client = tmp / "client.c"
        client.write_text("extern unsigned parse(unsigned);\nint main(void) { return parse(41) != 42; }\n")
        subprocess.run(["clang", client, out.with_suffix(".dylib"), "-o", tmp / "client"], check=True, timeout=30)
        subprocess.run([tmp / "client"], check=True, timeout=10)
    out.unlink()

    def reject(file, why, *extra, target=out):
        msg = laser("build", file, *NONE, *extra, "-o", target, fails=True)
        assert why in msg and not target.exists(), msg

    reject(KERNEL, "raw record Timer")
    reject(R / "tests/instructions.lsr", "handwritten instructions for find")
    reject(source, "default settings", "--flags=-O0")
    reject(source, "default settings", target=tmp / "result.h")
    reject(source, "default settings", "--js")
    reject(source, "single output", "-o", tmp / "other.c")
    reject(source, "not allowed", "--no-extern", "parse")
    for name in ("secret", "unique"):
        source.write_text(CLEAN + f"fn unused() -> u64: return {name}()\n")
        reject(source, "system randomness")
    source.write_text("use items\n" + CLEAN)
    imported = tmp / "items.lsr"
    imported.write_text("fn item(): pass\n")
    laser("build", source, "-o", out)
    out.unlink()
    imported.write_text("extern fn item()\n")
    reject(source, "extern item")
    imported.write_text("fn item(): pass\n")
    side = imported.with_suffix(".c")
    side.write_text("void item(void) {}\n")
    reject(source, "native companion items.c")
    assert "will not overwrite" in laser("build", source, *NONE, "-o", side, fails=True)
    assert side.read_text() == "void item(void) {}\n"


def named(tmp):
    mixed, out = tmp / "mixed.lsr", tmp / "mixed.o"
    mixed.write_text(CLEAN + CALLS)
    opt = ("build", mixed, "--no-extern", "parse", "-o", out)
    laser(*opt, "--no-extern", "salt")
    previous = out.read_bytes()
    for name, why in [("f", "calls send"), ("g", "no public function"), ("typo", "no public function")]:
        assert why in laser(*opt, "--no-extern", name, fails=True)
        assert out.read_bytes() == previous
    mixed.write_text(CALLS + "pub fn parse(x: u32): g(x)\n")
    assert "calls send" in laser(*opt, fails=True)
    # An S declaration alone cannot describe whether send writes a byte.
    side = mixed.with_suffix(".c")
    reports = []
    for body in ("", "putchar(x);"):
        side.write_text("#include <stdio.h>\nvoid send(unsigned x) { " + body + " }\n")
        reports.append(laser("effects", mixed, "parse"))
    assert reports[0] == reports[1] and "extern send" in reports[0]
    disk = R / "examples/storage/disk.lsr"
    laser("build", disk, "--no-extern", "replay", "-o", tmp / ("d.dylib" if sys.platform == "darwin" else "d.so"))
    assert "replace[host]" in laser("build", disk, "--no-extern", "live", "-o", out, fails=True)


def companion(tmp):
    source, out = tmp / "maths.lsr", tmp / "maths.o"
    source.with_suffix(".c").write_text("double fmod(double x, double y) { return x; }\n")
    for local in (True, False):
        promise = "\tships no extern\n" if local else ""
        source.write_text(f"""extern fn fmod(x, y: f64) -> f64
pub fn parse(x: u32) -> u32:
{promise}	return x +% 1
pub fn calc(x: f64) -> f64: return fmod(x, 2.0)
""")
        options = () if local else ("--no-extern", "parse")
        error = laser("build", source, *options, "-o", out, fails=True)
        assert "C has a function called fmod, and Clang goes by that name" in error and not out.exists(), error


def held_output(tmp):
    from who_holds import LOST
    head = (R / "tests/who_holds.txt").read_text().split("--------\n", 1)[0]
    (tmp / "cage.lsr").write_text(head.split("\n\n", 1)[1])
    source = tmp / "loans.lsr"
    source.write_text(LOST + CLEAN)
    for target in (tmp / "prior.o", tmp / "cage.c"):
        target.write_bytes(b"existing")
        error = laser("build", source, "--no-extern", "parse", "-o", target, fails=True)
        assert "nobody held" in error and target.read_bytes() == b"existing", error


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        os.environ["LASER_CACHE"] = str(Path(folder) / "cache")
        for test in (inspect, lowering, whole, named, companion, held_output):
            test(Path(folder))
            print(test.__name__, "passed")
