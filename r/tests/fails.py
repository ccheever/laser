"""Doors that can fail, called from C and from Rust: fails.lsr. Each gives what the sum says for C if it fails, and a caller in S gets the failure. Usage: fails.py"""
import subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER, FILE = HERE.parent / "laser.py", HERE / "fails.lsr"
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
C = r"""#include "fails.h"
#include <stdio.h>
int main(void) {
  Heap h = { {7, 8}, 2 };
  printf("%llx %llx %llu %llx\n", (long long)half(8), (long long)half(3), (long long)same(4), (long long)same(5));
  printf("%llu %llx %llx %u\n", (long long)twice(&h, 6), (long long)twice(&h, 7), (long long)twice(&h, 6), h.left);
  h.left = 3; printf("%llu %d %d %u\n", (long long)twice(&h, 10), take(&h, 2), take(&h, 1), h.left);
  printf("%d %d %d %llx %llx\n", near(5), near(-101), near(101), (long long)at(&h, 1), (long long)at(&h, 64));
}
"""
RUST = r"""mod fails; use fails::*;
fn main() {
    let mut h: Heap = unsafe { std::mem::zeroed() }; h.b[0] = 7; h.b[1] = 8; h.left = 2;
    println!("{:x} {:x} {} {:x}", half(8), half(3), same(4), same(5));
    println!("{} {:x} {:x} {}", twice(&mut h, 6), twice(&mut h, 7), twice(&mut h, 6), h.left);
    h.left = 3; let (a, b, c) = (twice(&mut h, 10), take(&mut h, 2), take(&mut h, 1)); println!("{} {} {} {}", a, b as i32, c as i32, h.left);
    println!("{} {} {} {:x} {:x}", near(5), near(-101), near(101), at(&h, 1), at(&h, 64));
}
"""
SAYS = """4 ffffffff00000001 4 ffffffff00000001
6 ffffffff00000001 ffffffff00000001 0
99 1 0 0
5 -7 -7 8 ffffffff00000001
"""

OLD = "const BAD = 5\nsum Gone for C u64(BAD): Gone\npub fn a(x: u32) -> u64 or Gone:\n\tif x == 1: return Gone.Gone\n\treturn x\n"
JS = "sum Plain: Low\npub fn half(x: u32) -> f64 or Plain:\n\tif x % 2 == 1: return Plain.Low\n\treturn f64(x / 2)\n"
FROM_C = "sum Thrown for C i32(1): Thrown, Lost\nextern fn reason(x: u32) -> Thrown\npub fn asks(x: u32) -> i32 or Thrown:\n\tif x > 3: return reason(x)\n\treturn 7\n"
ALONE = OLD + "pub fn b(x: u32) -> u64:\n\tfine(a(x))\n\treturn 2\n"
# Found by two attackers on 28 December 2026: a program, what is asked, and what the answer has to have in it.
MORE = [(OLD.replace("5", "6"), ["ask", "it.lsr", "a_as_before", "--old", "old.lsr"], "a: not compared, because what goes in or comes out has changed"), (OLD, ["build", "it.lsr", "-o", "it.h"], None),
        (JS, ["check", "it.lsr"], "1 of 1 function proved to fail no check"), (JS, ["stops", "it.lsr"], "1 of 1 functions fail no check"), (JS, ["build", "it.lsr", "-o", "it.c"], "Lend it a place for the rest: `edit to: f64`"),
        (FROM_C, ["check", "it.lsr"], "1 of 1 function proved to fail no check"), (ALONE, ["build", "it.lsr", "-o", "it.c"], "nobody uses what it gives")]


def run(*a, **k):
    return sp.run([str(x) for x in a], stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.STDOUT, text=True, **k)


def main():
    wrong = []
    with tempfile.TemporaryDirectory() as d:
        d = Path(d); (d / "main.c").write_text(C); (d / "main.rs").write_text(RUST)
        for out in ("fails.h", "fails.o", "fails.c", "fails.rs"):
            if (p := run(sys.executable, "-B", LASER, "build", FILE, "-o", d / out)).returncode: sys.exit(p.stdout)
        ways = {"C with the object": ["clang", "-O2", "-I", d, d / "main.c", d / "fails.o"], "C, all at once": ["clang", "-O2", "-flto", *NO_SLP, "-Wl,-mllvm,-vectorize-slp=false", "-I", d, d / "main.c", d / "fails.c"],
                "Rust": ["rustc", "--edition=2024", "-O", d / "main.rs", "-C", f"link-arg={d / 'fails.o'}"]}
        for name, command in ways.items():
            try: p = run(*command, "-o", d / "main", cwd=d)
            except FileNotFoundError: print(f"no {command[0]} here, so {name} isn't tried"); continue
            said = p.stdout if p.returncode else run(d / "main").stdout
            if said != SAYS: wrong.append(f"{name}: {said}")
        (d / "old.lsr").write_text(OLD)
        for text, ask, want in MORE:
            (d / "it.lsr").write_text(text); said = run(sys.executable, "-B", LASER, *ask, cwd=d).stdout
            if want is None: said, want = (d / "it.h").read_text(), "BAD"
            if want not in said: wrong.append(f"{' '.join(ask)}: {said[-400:]}")
    print("\n".join(wrong) or "fails.py: C and Rust get what the sum says"); return bool(wrong)


sys.exit(main())
