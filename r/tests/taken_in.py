"""Does C take a `pub` function of S into its own loop when both are linked with LTO, thin or full? The header has to give it the same name in the linker that the .c does (LLP 0068.017). Also: is everything that the header names still there without LTO?"""
import subprocess
import sys
import tempfile
from pathlib import Path

LASER = Path(__file__).parent.parent / "laser.py"
sys.path.append(str(LASER.parent))
from joins import NO_SLP, linked  # noqa: E402
S = """record Row:
	n: u32
	at: u32[64]
pub fn at(r: Row, i: u32) -> u32: return r.at[i & 63] +% r.n
pub fn class(edit r: Row, i: u32): r.n = i
extern fn told(n: u32)
pub fn tell(n: u32): told(n)
"""
C = """#include "it.h"
#include <stdio.h>
void told(uint32_t n) { printf("told %u\\n", n); }
__attribute__((noinline)) uint32_t sum(const Row *r, uint32_t n) { uint32_t s = 0; for (uint32_t i = 0; i < n; i++) s = s * 3 + at(r, i); return s; }
int main(void) { static Row r; for (int i = 0; i < 64; i++) r.at[i] = i; class_(&r, 7); tell(5); printf("%u\\n", sum(&r, 1000)); return 0; }
"""


def main():
    bad = 0
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        (d / "it.lsr").write_text(S)
        (d / "main.c").write_text(C)
        for out in ("it.h", "out.c"):
            subprocess.run([sys.executable, "-B", LASER, "build", "it.lsr", "-o", out], cwd=d, check=True, timeout=100)
        said = {}
        for how in ("", "-flto=thin", "-flto"):
            done = subprocess.run(["clang", "-O3", "-w", *NO_SLP, *([linked()] if how else []), *how.split(), "main.c", "out.c", "-I", LASER.parent, "-o", "a.out"], cwd=d, capture_output=True, text=True, timeout=100)
            if done.returncode:
                bad += 1
                print(f"{how or 'without LTO'}: it isn't linked: {done.stderr.strip().splitlines()[0]}")
                continue
            said[how] = subprocess.run([d / "a.out"], capture_output=True, text=True, timeout=20).stdout
            code = subprocess.run(["objdump", "-d", d / "a.out"], capture_output=True, text=True, timeout=60).stdout
            body = next((x for x in code.split("\n\n") if "sum>:" in x), "")
            called = [x for x in body.splitlines() if "\tbl\t" in x or "\tcall" in x]
            if not body or how and called:
                bad += 1
                print(f"{how}: C still calls it: {called[:1]}")
        if len(set(said.values())) != 1 or not said[""].startswith("told 5\n"):
            bad += 1
            print("they don't say the same:", said)
    print("taken into C: ok" if not bad else f"{bad} wrong")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main())
