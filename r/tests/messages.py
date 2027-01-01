"""Messages about more than one file: they say where the other thing is. LLP 0068.027.000."""
import subprocess as sp, sys, tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "laser.py"
CASES = [
    ("a function of this file hides one of the language", "main.lsr:2: whole takes 2, not 1, and hides the one of the language",
     {"main": "fn whole(n: u32, neg: bool) -> i64: return 1 if neg else i64(n)\npub fn go(x: f64) -> i64: return whole(x)\n"}),
    ("one of a file that is used, and of the language", "main.lsr:2: whole is at fast.lsr:1, and the language has something called whole too. So call that one something else. Or `use fast as f` tells them apart, and then it is `f_whole`",
     {"main": "use fast\npub fn go(x: f64) -> i64: return whole(x)\n", "fast": "fn whole(n: u32, neg: bool) -> i64: return 1 if neg else i64(n)\n"}),
    ("a function of another file", "main.lsr:2: far (fast.lsr:1) takes 2, not 1", {"main": "use fast\npub fn go(x: u32) -> u32: return far(x)\n", "fast": "fn far(n: u32, neg: bool) -> u32: return n if neg else 0\n"}),
    ("one of the same file", "main.lsr:2: far takes 2, not 1", {"main": "fn far(n: u32, neg: bool) -> u32: return n if neg else 0\npub fn go(x: u32) -> u32: return far(x)\n"}),
    ("a way round over three files", "main.lsr:3: a cannot become part of whoever calls it, because it comes back to itself: a, b (two.lsr:1), c (three.lsr:2), a",
     {"main": "use two\nuse three\ninline fn a(n: u32) -> u32: return 0 if n == 0 else b(n - 1)\npub fn go(n: u32) -> u32: return a(n)\n", "two": "fn b(n: u32) -> u32: return c(n)\n",
      "three": "const Z = 0\nfn c(n: u32) -> u32: return a(n) + Z\n"}),
    ("a record in itself, by way of an array and of another one", "main.lsr:1: A would contain itself", {"main": "record A: b: B[2]\nrecord B: a: A, n: u32\npub fn go(xs: A[], k: u32) -> u32: return xs[k].b[1].n\n"}),
    ("a sum in itself", "main.lsr:1: T would contain itself", {"main": "sum T: Leaf, Two(a: T[2])\npub fn go(x: T) -> u32: return 1\n"}),
    ("a file is no value", "main.lsr:4: two is a file and no value, so what is in it is called by its name alone. If something else here has that name, `use two as t` puts `t_` in front of the ones in there",
     {"main": "use two\npub fn go(x: u32) -> u32:\n\tlet keys = x\n\treturn two.keys() + keys\n", "two": "fn keys() -> u32: return 1\n"}),
    ("what a method changes, in another file", "main.lsr:3: look (two.lsr:2) looks at b.w, and more, further on in this call, changes that. So give it a name first: `let x = more(…)`",
     {"main": "use two\nfn go(edit b: Box) -> u32:\n\treturn look(b.w, 1 + b.more())\npub fn all(edit b: Box) -> u32: return go(edit b)\n",
      "two": "record Box: w: u32[4]\nfn look(w: u32[4], n: u32) -> u32: return w[n % 4]\nfn more(edit b: Box) -> u32:\n\tb.w[0] +%= 1\n\treturn b.w[0]\n"}),
    ("another one of that name fits", "main.lsr:3: main.enter takes 4, not 3. The enter at world.lsr:1 takes 3, and this one hides it. After `use world as x` that one is `x_enter`",
     {"main": "use world\nfn enter(a, b, c, d: u32) -> u32: return a +% b +% c +% d\npub fn go() -> u32: return enter(1, 2, 3)\n", "world": "fn enter(a, b, c: u32) -> u32: return a +% b +% c\n"}),
    ("a vector has one of its own, and so does a file that is used", "main.lsr:2: each u8x16 has last, and there is a function of that name at two.lsr:1. `last(…)` without the dot is the function",
     {"main": "use two\npub fn go(a: u8[16]) -> u32: return u8x16(a).last()\n", "two": "fn last(x: u8x16) -> u32: return 99\n"}),
    ("open for what the file is given", "part.lsr:1: this file is given N by the one that uses it, so N is known here without `open`",
     {"main": "use part with T = u32, N = 3\nconst CAP = 7\npub fn go(a: u32) -> u32: return best(a)\n", "part": "open CAP, N\nfn best(a: T) -> u32: return CAP +% N +% a\n"}),
    ("a file doesn't have it", "main.lsr:2: world.lsr has no LATER", {"main": "use world as w\nconst A: u32 = w_LATER\npub fn go() -> u32: return A\n", "world": "const NOW: u32 = 3\n"}),
    ("a copy that finds no memory in a line with an else", "main.lsr:7: if there is no memory left for a copy, the program stops, and no `else` takes that. So copy in a line before, or leave out the `else`, main.lsr:3 with T = Box",
     {"main": "record Box: items: u8[+]\nfn many(edit xs: T[+], n: u32, v: T) -> u32:\n\txs.add_many(n, v) else: return 999\n\treturn xs.len\npub fn go(n: u32) -> u32:\n\tvar xs: Box[+] = []\n\treturn many(edit xs, n, Box())\n"}),
    ("the same without a type that is given", "main.lsr:3: if there is no memory left for a copy, the program stops, and no `else` takes that. So copy in a line before, or leave out the `else`",
     {"main": "record Box: items: u8[+]\nfn two(b: Box) -> u32:\n\tlet c = copy(b) else: return 7\n\treturn c.items.len\npub fn go() -> u32: return two(Box())\n"}),
    *((f"no stack holds what is made here, {way}", "main.lsr:4: what is made here would need 128 MB of the stack, and none is that large. Whoever calls this can lend it: `edit x: Big`",
       {"main": f"record Big: a, b: u8[0x4000000]\nfn peek(x: u8[], i: u32) -> u8: return x[i]\nfn look(b: Big, i: u32) -> u8: return b.a[i]\npub fn go(i: u32) -> u8: return {what}\n"})
      for way, what in (("an element", "Big().a[i]"), ("a piece", "peek(Big().a, i)"), ("all of it", "look(Big(), i)"))),
    *((f"a loop that changes what it goes through, {way}", "main.lsr:3: what the loop goes through is over in the next turn: what it leads to may have moved or ended at line 4. Change it after the loop, or go through a `copy`",
       {"main": f"pub fn go(edit xs: u32[+], ys: u32[], n: u32) -> u32:\n\tvar s = n\n\tfor v in {what}:\n\t\txs.add(1)\n\t\ts +%= v\n\treturn s\n"})
      for way, what in (("a piece", "xs[0..<min(n, xs.len)]"), ("one of two", "xs if n > 3 else ys"))),
    ("nor in a function", "main.lsr:2: world.lsr has no LATER", {"main": "use world as w\npub fn go() -> u32: return w_LATER\n", "world": "const NOW: u32 = 3\n"}),
]
WIDE = "extern fn clock_now() -> u64\nfn wide(n: u64) -> f64: return f64(n)\nlaw exact(n: u64): assert wide(n) >= 0\npub fn go() -> f64:\n\tlet t = clock_now()\n\treturn "
FAR = "main.lsr:6: `f64(…)` of what clock_now gives stops once that is over 9,007,199,254,740,992 and no float is equal to it. `rounded(…)` takes the nearest one"
AWAY = "extern fn far_away(x: u32) -> u32\nfn less(how, a, b: u32) -> bool: return a < b if how == 1 else far_away(a) < b\nlaw near(a, b: u32): assert less(1, a, b) == (a < b)\nlaw far(a, b: u32): assert less(a, a, b) or b <= a\n" \
    "pub fn go(how, a, b: u32) -> bool: return less(how, a, b)\n"
RUNS = [                                                    # what is said, or not, of a program that builds, by a command that ends with this
    ("build tells of a clock in a float", "build main.lsr -o x.c", 0, FAR, True, WIDE + "f64(t) / 1000\n"),
    ("not if it is rounded", "build main.lsr -o x.c", 0, FAR, False, WIDE + "rounded(t) / 1000\n"),
    ("not if somebody has looked", "build main.lsr -o x.c", 0, FAR, False, WIDE.replace("return ", "if t > 7: return 0\n\treturn ", 2).replace("if t > 7: return 0\n\treturn f64(n)", "return f64(n)") + "f64(t)\n"),
    ("stops says why no float is right", "stops main.lsr wide", 1, "    main.lsr:2: no f64 is equal to this number: `rounded(…)` takes the nearest", True, WIDE + "0\n"),
    ("a door that gives a list or fails", "build main.lsr -o x.c", 2, "main.lsr:2: C and Rust get one u8[+] from this and no `or Gone`. Lend it a place for the rest: `edit to: u8[+]`", True,
     "sum Gone: Empty\npub fn go(x: u32) -> u8[+] or Gone:\n\tif x == 0: return Gone.Empty\n\treturn []\n"),
    ("a law that gets to C that isn't here", "ask main.lsr far", 1, "far: this is a function of C, and nobody has it here, main.lsr:1 (", True, AWAY),
    ("one that doesn't get there", "ask main.lsr near", 0, "near: not found in ", True, AWAY),
    ("a library needs it", "build main.lsr -o x.dylib", 2, "nobody has far_away. What is `extern` is written in C, in the file of the same name with `.c`", True, AWAY),
    ("ask says it too", "ask main.lsr exact", 1, "exact: no f64 is equal to this number: `rounded(…)` takes the nearest, main.lsr:2 (", True, WIDE + "0\n"),
]


def main():
    bad = 0
    with tempfile.TemporaryDirectory() as d:
        for i, (what, want, files) in enumerate(CASES):
            at = Path(d, str(i))
            at.mkdir()
            for n, text in files.items():
                (at / f"{n}.lsr").write_text(text)
            for how in (["build", "main.lsr", "-o", "x.c"], ["stops", "main.lsr"]):
                done = sp.run([sys.executable, "-B", TOOL, *how], cwd=at, capture_output=True, text=True, stdin=sp.DEVNULL)
                said = (done.stdout + done.stderr).strip().split("\n")
                if done.returncode != 2 or want not in said:
                    bad += 1
                    print(f"{what}, {how[0]}: wanted\n  {want}\nand it ended with {done.returncode} and said\n  " + "\n  ".join(said[:6]))
        Path(d, "main.c").write_text("unsigned long long clock_now(void) { return 1; }\n")
        for what, how, code, want, there, text in RUNS:
            Path(d, "main.lsr").write_text(text)
            done = sp.run([sys.executable, "-B", TOOL, *how.split()], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
            if done.returncode != code or (want in done.stdout + done.stderr) != there:
                bad += 1
                print(f"{what}: {'wanted' if there else 'nobody wants'}\n  {want}\nand it ended with {done.returncode} and said\n  {(done.stdout + done.stderr)[:900]}")
    print(f"{2 * len(CASES) + len(RUNS) - bad} of {2 * len(CASES) + len(RUNS)} are right")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
