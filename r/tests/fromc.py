"""Constants from C: LLP 0068.027.003. They are what C says, and what isn't one is refused. The check file fails as soon as C, or a flag, says something else."""
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "laser.py"
C = """#include <stdint.h>
typedef enum Kind { K_A = 3, K_B, K_BIG = 0x7fffffff } Kind;
enum { K_LAST = K_B + 1, OTHER };
#define K_TEXT "no"
#define K_HALF 0.5
#define K_F(x) (x)
#define K_NEG (-7)
#define K_ALL UINT64_MAX
#define K_TOP (1ull << 63)
#define K_SIZE sizeof(struct S)
#define K_NONE
struct S { char a; long long b;
#ifdef WIDE
 long long c[4];
#endif
};
extern int k_var;
#define K_VAR k_var
"""
IS = {"K_A": 3, "K_B": 4, "K_BIG": 2**31 - 1, "K_LAST": 5, "K_NEG": -7, "K_ALL": 2**64 - 1, "K_TOP": 2**63, "K_SIZE": 16, "AT": 8}
bad = 0


def right(what, ok, said=""):
    global bad
    bad += not ok
    if not ok:
        print(f"WRONG: {what}\n{said[:600]}")


with tempfile.TemporaryDirectory() as t:
    run = lambda *a: sp.run(a, cwd=t, stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.STDOUT, text=True)
    take = lambda *a: run(sys.executable, "-B", str(TOOL), "from-c", *a)
    held = lambda *flags: run("clang", "-Wall", "-Wextra", "-Werror", "-fsyntax-only", "-ferror-limit=0", "in/s/w_check.c", *flags)
    d, w = Path(t), Path(t) / "in/s/w.lsrr"
    w.parent.mkdir(parents=True)
    (d / "in/one.h").write_text(C)
    whole = ("in/one.h", "-o", "in/s/w.lsrr", "K_*", "AT:u16=offsetof(struct S, b)")
    r = take(*whole)
    got = {m[1]: int(m[2], 0) for m in re.finditer(r"^const (\w+)(?:: u16)? = (\S+)$", w.read_text() if w.exists() else "", re.M)}
    right("the numbers", r.returncode == 0 and got == IS and "const AT: u16 = 8" in w.read_text() and all(x in r.stdout for x in ("K_HALF", "K_TEXT", "K_VAR")), f"{r.stdout}\n{got}")
    (d / "in/s/main.lsrr").write_text("use w\nfn top(x: u64) -> bool: return x >= K_TOP and x <= K_ALL\nlaw right(x: u64): assert top(x) == (x >> 63 == 1) and i32(0) - 7 == K_NEG and AT == u16(8)\n")
    r = run(sys.executable, "-B", str(TOOL), "ask", "in/s/main.lsrr", "--seconds", "0.1")
    right("S can use them", r.returncode == 0, r.stdout)
    right("the check holds", (r := held()).returncode == 0, r.stdout)
    right("a flag changes a struct", (r := held("-DWIDE")).returncode and "K_SIZE is not what w.lsrr says" in r.stdout and r.stdout.count("error:") == 1, r.stdout)
    right("the same flag here", (take(*whole, "--", "-DWIDE"), held("-DWIDE"))[1].returncode == 0 and "K_SIZE = 48" in w.read_text(), w.read_text())
    take(*whole)
    (d / "in/one.h").write_text(C.replace("K_A = 3", "K_A = 9"))
    r = held()
    right("a number changes", r.returncode and all(f"{k} is not what" in r.stdout for k in ("K_A", "K_B", "K_LAST")) and r.stdout.count("error:") == 3, r.stdout)
    was = w.read_text()
    for name, says in (("K_TEXT", "K_TEXT is no whole number"), ("K_HALF", "it is a float"), ("K_VAR", "K_VAR is no whole number"), ("K_ZZ", "undeclared"), ("Q*", "nothing in in/one.h begins with Q"), ("a b", "is neither a name")):
        r = take("in/one.h", "-o", "in/s/w.lsrr", "K_A", name)
        right(f"{name} is refused", r.returncode == 2 and says in r.stdout and w.read_text() == was, r.stdout)
    r = take("in/one.h", "-o", "in/s/main.lsrr", "K_A")
    right("a file by hand stays", r.returncode == 2 and "stays as it is" in r.stdout and "use w" in (d / "in/s/main.lsrr").read_text(), r.stdout)
    r = take("in/none.h", "-o", "in/s/x.lsrr", "K_A")
    right("no such header", r.returncode == 2 and "none.h" in r.stdout and not (d / "in/s/x.lsrr").exists(), r.stdout)
print(f"constants from C: {bad} wrong")
sys.exit(bad > 0)
