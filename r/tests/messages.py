"""Messages about more than one file: they say where the other thing is. LLP 0068.027.000."""
import subprocess as sp, sys, tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "laser.py"
CASES = [
    ("a function of this file hides one of the language", "main.lsrr:2: whole takes 2, not 1, and hides the one of the language",
     {"main": "fn whole(n: u32, neg: bool) -> i64: return 1 if neg else i64(n)\npub fn go(x: f64) -> i64: return whole(x)\n"}),
    ("one of a file that is used, and of the language", "main.lsrr:2: whole is at fast.lsrr:1, and the language has something called whole too. So call that one something else. Or `use fast as f` tells them apart, and then it is `f_whole`",
     {"main": "use fast\npub fn go(x: f64) -> i64: return whole(x)\n", "fast": "fn whole(n: u32, neg: bool) -> i64: return 1 if neg else i64(n)\n"}),
    ("a function of another file", "main.lsrr:2: far (fast.lsrr:1) takes 2, not 1", {"main": "use fast\npub fn go(x: u32) -> u32: return far(x)\n", "fast": "fn far(n: u32, neg: bool) -> u32: return n if neg else 0\n"}),
    ("one of the same file", "main.lsrr:2: far takes 2, not 1", {"main": "fn far(n: u32, neg: bool) -> u32: return n if neg else 0\npub fn go(x: u32) -> u32: return far(x)\n"}),
    ("a way round over three files", "main.lsrr:3: a cannot become part of whoever calls it, because it comes back to itself: a, b (two.lsrr:1), c (three.lsrr:2), a",
     {"main": "use two\nuse three\ninline fn a(n: u32) -> u32: return 0 if n == 0 else b(n - 1)\npub fn go(n: u32) -> u32: return a(n)\n", "two": "fn b(n: u32) -> u32: return c(n)\n",
      "three": "const Z = 0\nfn c(n: u32) -> u32: return a(n) + Z\n"}),
    ("a file is no value", "main.lsrr:4: two is a file and no value, so what is in it is called by its name alone. If something else here has that name, `use two as t` puts `t_` in front of the ones in there",
     {"main": "use two\npub fn go(x: u32) -> u32:\n\tlet keys = x\n\treturn two.keys() + keys\n", "two": "fn keys() -> u32: return 1\n"}),
    ("what a method changes, in another file", "main.lsrr:3: look (two.lsrr:2) looks at b.w, and more, further on in this call, changes that. So give it a name first: `let x = more(…)`",
     {"main": "use two\nfn go(edit b: Box) -> u32:\n\treturn look(b.w, 1 + b.more())\npub fn all(edit b: Box) -> u32: return go(edit b)\n",
      "two": "record Box: w: u32[4]\nfn look(w: u32[4], n: u32) -> u32: return w[n % 4]\nfn more(edit b: Box) -> u32:\n\tb.w[0] +%= 1\n\treturn b.w[0]\n"}),
    ("another one of that name fits", "main.lsrr:3: main.enter takes 4, not 3. The enter at world.lsrr:1 takes 3, and this one hides it. After `use world as x` that one is `x_enter`",
     {"main": "use world\nfn enter(a, b, c, d: u32) -> u32: return a +% b +% c +% d\npub fn go() -> u32: return enter(1, 2, 3)\n", "world": "fn enter(a, b, c: u32) -> u32: return a +% b +% c\n"}),
    ("a vector has one of its own, and so does a file that is used", "main.lsrr:2: each u8x16 has last, and there is a function of that name at two.lsrr:1. `last(…)` without the dot is the function",
     {"main": "use two\npub fn go(a: u8[16]) -> u32: return u8x16(a).last()\n", "two": "fn last(x: u8x16) -> u32: return 99\n"}),
    ("open for what the file is given", "part.lsrr:1: this file is given N by the one that uses it, so N is known here without `open`",
     {"main": "use part with T = u32, N = 3\nconst CAP = 7\npub fn go(a: u32) -> u32: return best(a)\n", "part": "open CAP, N\nfn best(a: T) -> u32: return CAP +% N +% a\n"}),
    ("a file doesn't have it", "main.lsrr:2: world.lsrr has no LATER", {"main": "use world as w\nconst A: u32 = w_LATER\npub fn go() -> u32: return A\n", "world": "const NOW: u32 = 3\n"}),
    ("nor in a function", "main.lsrr:2: world.lsrr has no LATER", {"main": "use world as w\npub fn go() -> u32: return w_LATER\n", "world": "const NOW: u32 = 3\n"}),
]
WIDE = "extern fn clock_now() -> u64\nfn wide(n: u64) -> f64: return f64(n)\nlaw exact(n: u64): assert wide(n) >= 0\npub fn go() -> f64:\n\tlet t = clock_now()\n\treturn "
FAR = "main.lsrr:6: `f64(…)` of what clock_now gives stops once that is over 9,007,199,254,740,992 and no float is equal to it. `rounded(…)` takes the nearest one"
AWAY = "extern fn far_away(x: u32) -> u32\nfn less(how, a, b: u32) -> bool: return a < b if how == 1 else far_away(a) < b\nlaw near(a, b: u32): assert less(1, a, b) == (a < b)\nlaw far(a, b: u32): assert less(a, a, b) or b <= a\n" \
    "pub fn go(how, a, b: u32) -> bool: return less(how, a, b)\n"
RUNS = [                                                    # what is said, or not, of a program that builds, by a command that ends with this
    ("build tells of a clock in a float", "build main.lsrr -o x.c", 0, FAR, True, WIDE + "f64(t) / 1000\n"),
    ("not if it is rounded", "build main.lsrr -o x.c", 0, FAR, False, WIDE + "rounded(t) / 1000\n"),
    ("not if somebody has looked", "build main.lsrr -o x.c", 0, FAR, False, WIDE.replace("return ", "if t > 7: return 0\n\treturn ", 2).replace("if t > 7: return 0\n\treturn f64(n)", "return f64(n)") + "f64(t)\n"),
    ("stops says why no float is right", "stops main.lsrr wide", 1, "    main.lsrr:2: no f64 is equal to this number: `rounded(…)` takes the nearest", True, WIDE + "0\n"),
    ("a door that gives a list or fails", "build main.lsrr -o x.c", 2, "main.lsrr:2: C and Rust get one u8[+] from this and no `or Gone`. Lend it a place for the rest: `edit to: u8[+]`", True,
     "sum Gone: Empty\npub fn go(x: u32) -> u8[+] or Gone:\n\tif x == 0: return Gone.Empty\n\treturn []\n"),
    ("a law that gets to C that isn't here", "ask main.lsrr far", 1, "far: this is a function of C, and nobody has it here, main.lsrr:1 (", True, AWAY),
    ("one that doesn't get there", "ask main.lsrr near", 0, "near: not found in ", True, AWAY),
    ("a library needs it", "build main.lsrr -o x.dylib", 2, "nobody has far_away. What is `extern` is written in C, in the file of the same name with `.c`", True, AWAY),
    ("ask says it too", "ask main.lsrr exact", 1, "exact: no f64 is equal to this number: `rounded(…)` takes the nearest, main.lsrr:2 (", True, WIDE + "0\n"),
]


def main():
    bad = 0
    with tempfile.TemporaryDirectory() as d:
        for i, (what, want, files) in enumerate(CASES):
            at = Path(d, str(i))
            at.mkdir()
            for n, text in files.items():
                (at / f"{n}.lsrr").write_text(text)
            for how in (["build", "main.lsrr", "-o", "x.c"], ["stops", "main.lsrr"]):
                done = sp.run([sys.executable, "-B", TOOL, *how], cwd=at, capture_output=True, text=True, stdin=sp.DEVNULL)
                said = (done.stdout + done.stderr).strip().split("\n")
                if done.returncode != 2 or want not in said:
                    bad += 1
                    print(f"{what}, {how[0]}: wanted\n  {want}\nand it ended with {done.returncode} and said\n  " + "\n  ".join(said[:6]))
        Path(d, "main.c").write_text("unsigned long long clock_now(void) { return 1; }\n")
        for what, how, code, want, there, text in RUNS:
            Path(d, "main.lsrr").write_text(text)
            done = sp.run([sys.executable, "-B", TOOL, *how.split()], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
            if done.returncode != code or (want in done.stdout + done.stderr) != there:
                bad += 1
                print(f"{what}: {'wanted' if there else 'nobody wants'}\n  {want}\nand it ended with {done.returncode} and said\n  {(done.stdout + done.stderr)[:900]}")
    print(f"{2 * len(CASES) + len(RUNS) - bad} of {2 * len(CASES) + len(RUNS)} are right")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
