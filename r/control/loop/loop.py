"""An interpreter's loop in S against C, by turns: python3 -B control/loop/loop.py [ROUNDS]. Each number is cycles against C with a function for each instruction, with the middle half of the pairs."""
import re, statistics as st, subprocess as sp, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
FLAGS = "-O3 -mcpu=apple-m1 -fno-strict-aliasing -ffp-contract=off -fno-math-errno -fno-stack-protector -mno-outline -w".split()
SIZE = {0: 6, 1: 6, 2: 8, 3: 8, 4: 8, 5: 8, 6: 10, 7: 6, 8: 8, 9: 8, 10: 8, 11: 10, 12: 4, 13: 4}
K, MOV, ADD, SUB, MUL, ADDK, JLT, JMP, GETI, SETI, GETP, CALL, RET, HALT = SIZE
# Constants: 0, 1, -1, -2, 2, how many rounds, two arrays, an object, how many turns, and what `fib` is asked. A word is a place in the code.
PROGRAMS = {
    "fib": [(K, 0, 10), (CALL, 1, 0, "fib"), (HALT, 1), "fib", (K, 1, 4), (JLT, 0, 1, "small"), (ADDK, 8, 0, 2), (CALL, 2, 8, "fib"), (ADDK, 8, 0, 3), (CALL, 3, 8, "fib"), (ADD, 2, 2, 3), (RET, 2),
            "small", (RET, 0)],
    "dot": [(K, 0, 0), (K, 9, 5), (K, 1, 6), (K, 2, 7), (K, 8, 9), (K, 5, 0), "outer", (K, 3, 0), "inner", (GETI, 4, 1, 3), (GETI, 6, 2, 3), (MUL, 4, 4, 6), (ADD, 5, 5, 4), (SETI, 1, 3, 6),
            (ADDK, 3, 3, 1), (JLT, 3, 8, "inner"), (ADDK, 0, 0, 1), (JLT, 0, 9, "outer"), (HALT, 5)],
    "prop": [(K, 0, 0), (K, 9, 5), (K, 1, 8), (K, 8, 9), (K, 5, 0), "outer", (K, 3, 0), "inner", (GETP, 4, 1, 0), (GETP, 6, 1, 1), (ADD, 4, 4, 6), (GETP, 7, 1, 2), (SUB, 4, 4, 7), (ADD, 5, 5, 4),
             (MOV, 2, 5), (ADDK, 3, 3, 1), (JLT, 3, 8, "inner"), (ADDK, 0, 0, 1), (JLT, 0, 9, "outer"), (HALT, 5)]}


def code(lines):
    """Its words. A jump says how far it goes in bytes, and a call where to."""
    at, places, out = 0x10000, {}, []
    for x in lines:
        if isinstance(x, str):
            places[x] = at
        else:
            at += SIZE[x[0]]
    at = 0x10000
    for x in lines:
        if not isinstance(x, str):
            for n in x:
                n = [n] if not isinstance(n, str) else [(n := places[n] - at * (x[0] != CALL)) & 0xffff, n >> 16 & 0xffff]
                out += n
            at += SIZE[x[0]]
    return out


def main(rounds):
    with tempfile.TemporaryDirectory() as d:
        Path(d, "prog.h").write_text("".join(f"static const u16 {n}_[] = {{{', '.join(map(str, code(x)))}}};\n" for n, x in PROGRAMS.items()))
        sp.run([sys.executable, "-B", HERE.parent.parent / "laser.py", "build", HERE / "loop.lsrr", "-o", Path(d, "s.c")], check=True)
        for name, how in ("tail", ["-DTAIL"]), ("goto", []), ("S", ["-DS_", "s.c"]):
            sp.run(["clang", *FLAGS, "-I.", *how, HERE / "loop.c", "-o", name], cwd=d, check=True)

        def once(name, program):
            done = sp.run(["/usr/bin/time", "-l", "./" + name, program], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL)
            return *(int(re.search(rf"(\d+)\s+{x}", done.stderr)[1]) / 1e6 for x in ("instructions retired", "cycles elapsed")), done.stdout
        for program in PROGRAMS:
            ran, names = {}, ["tail", "goto", "S"]
            for k in range(rounds):
                for name in names[::1 if k % 2 else -1]:
                    ran.setdefault(name, []).append(once(name, program))
            assert len({x[2] for all_ in ran.values() for x in all_}) == 1, "they don't agree"
            for name in names:
                r = sorted(b[1] / a[1] for a, b in zip(ran["tail"], ran[name]))
                print(f"{program:5} {name:5} {st.median(x[0] for x in ran[name]):6.0f} M instructions {st.median(x[1] for x in ran[name]):6.0f} M cycles  {st.median(r):.3f} [{r[len(r) // 4]:.3f} {r[-1 - len(r) // 4]:.3f}]")


if __name__ == "__main__":
    main(int(sys.argv[1]) if sys.argv[1:] else 11)
