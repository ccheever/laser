"""A file may have more than 65,536 lines, and everybody who names a line in it names the right one, also in the file after it. python3 -B tests/long.py"""
import subprocess as sp
import sys
import tempfile
from pathlib import Path

LASER = Path(__file__).resolve().parent.parent / "laser.py"
sys.path.append(str(LASER.parent))
from joins import NO_SLP  # noqa: E402
EDGE = 1 << 16
BESIDE = "pub fn low(x: u32) -> u32:\n\tlet y = x\n\treturn 7 / y\n"
MAIN = '#include <stdlib.h>\n#include "a.h"\nint main(int n, char **v) { u32 k = atoi(v[1]); return (k == 1 ? high(0) : k == 2 ? low(0) : k == 3 ? edge(0) : high(7) - 1) != 0; }\n'.replace("u32 k", "uint32_t k")


def text(wrong=""):
    """Line EDGE divides, and so does the one 500 lines below. The law there doesn't hold for 5."""
    rows = ["use b", "pub fn first(x: u32) -> u32: return low(x)"] + ["// nothing"] * EDGE * 2
    rows[EDGE - 2:EDGE] = ["pub fn edge(x: u32) -> u32:", "\treturn 7 / x"]
    rows[EDGE + 498:EDGE + 501] = ["pub fn high(x: u32) -> u32:", "\treturn 7 / x", "law five(x: u32): assert x != 5"]
    return "\n".join(rows + [wrong] * bool(wrong)) + "\n"


def main():
    bad = []
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)

        def laser(*how):
            done = sp.run([sys.executable, "-B", LASER, *how], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
            return done.stdout + done.stderr

        def look(what, said, *parts):
            bad.extend(f"{what} doesn't say {x!r}: {said[:300]}" for x in parts if x not in said)

        (d / "b.lsr").write_text(BESIDE)
        (d / "a.lsr").write_text(text())
        (d / "main.c").write_text(MAIN)
        said = laser("build", "a.lsr", "-o", "a.c", "-o", "a.h")
        done = sp.run(["clang", "-O1", "-w", *NO_SLP, "main.c", "a.c", "-o", "a"], cwd=d, capture_output=True, text=True)
        if done.returncode:
            print(said[:600] or done.stderr[:600])
            return 1
        for k, where in (1, f"a.lsr:{EDGE + 500}"), (2, "b.lsr:3"), (3, f"a.lsr:{EDGE}"):
            look(f"program {k}", sp.run(["./a", str(k)], cwd=d, capture_output=True, text=True).stderr, where + "\n")
        bad += ["the program is wrong"] * bool(sp.run(["./a", "4"], cwd=d).returncode)
        said = laser("build", "a.lsr", "-o", "a.o", "--parts")
        done = sp.run(["clang", "-O1", "-w", "main.c", "a.o", "-o", "parts"], cwd=d, capture_output=True, text=True)
        for k, where in (1, f"a.lsr:{EDGE + 500}"), (2, "b.lsr:3"), (3, f"a.lsr:{EDGE}"):
            look(f"program {k} in parts", said if done.returncode else sp.run(["./parts", str(k)], cwd=d, capture_output=True, text=True).stderr, where + "\n")
        said = laser("build", "a.lsr", "--wasm", "js")
        for name, where in ("high", f"a.lsr:{EDGE + 500}"), ("low", "b.lsr:3"), ("edge", f"a.lsr:{EDGE}"):
            done = sp.run(["node", "-e", f"import('./js/a.mjs').then(m => m.{name}(0)).catch(x => console.log(x.message + ':'))"], cwd=d, capture_output=True, text=True)
            look(f"{name} in JavaScript", said + done.stdout + done.stderr, where + ":")
        look("stops", laser("stops", "a.lsr"), f"a.lsr:{EDGE}:", f"a.lsr:{EDGE + 500}:", "b.lsr:3:")
        look("check", laser("check", "a.lsr"), f"a.lsr:{EDGE + 501}")
        look("show", laser("show", "a.lsr", "high"), str(EDGE + 500))
        (d / "a.lsr").write_text(text().replace("return 7 / x\nlaw", "return 8 / x\nlaw"))        # one function is another one, and the rest is remembered
        laser("build", "a.lsr", "-o", "again.c")
        laser("build", "a.lsr", "-o", "whole.c", "--whole")
        bad += ["what was kept is not what a build from nothing gives"] * ((d / "again.c").read_bytes() != (d / "whole.c").read_bytes())
        for wrong, where in ("fn no() -> u32: return nobody", f"a.lsr:{EDGE * 2 + 3}"), ("fn no( ->", f"a.lsr:{EDGE * 2 + 3}"):
            (d / "a.lsr").write_text(text(wrong))
            look("a mistake", laser("build", "a.lsr", "-o", "a.c"), where + ":")
    print("\n".join(bad) or f"lines {EDGE}, {EDGE + 500} and {EDGE * 2 + 3} are named right by all tools, and so is line 3 of the file after them")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
