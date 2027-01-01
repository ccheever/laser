"""How long the same work takes: python3 -B measure.py [SECONDS FOR EACH PAIR]. Pairs are taken one right after the other, in changing order, because the machine does other things too.
The number is the middle of all quotients, and the interval holds it in 95% of drawings from them. `again` is the same program against itself: so much is noise."""
import random, statistics, subprocess as sp, sys, tempfile, time, os
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parents[2] / "r"
PAIRS = [("frames of 64 KB go round", "s frames 20000 65536", "rs frames 20000 65536", 1.10), ("small ones, one way", "s small 10000000", "rs small 10000000", 1.10), ("to and fro", "s fro 50000", "rs fro 50000", 1.10),
         ("uneven row, Rust", "s row 5000 64 5000", "rs row 5000 64 5000", 1.10),
         *((f"uneven row, rounds of {k}", "s row 5000 64 5000", f"s rounds 5000 {k} 5000", .8) for k in (16, 64, 128, 256)),
         *((f"uneven row, room for {k}, rounds of {k}", f"s row 5000 {k} 5000", f"s rounds 5000 {k} 5000", .8) for k in (4, 16)),
         ("one waits in C, rounds", "s wait 2000 0 50000", "s wait_rounds 2000 0 50000", .8), ("again", "s row 5000 64 5000", "s row 5000 64 5000", None)]


def main():
    each = float(sys.argv[1]) if len(sys.argv) > 1 else 5
    with tempfile.TemporaryDirectory() as d:
        sp.run([sys.executable, "-B", R / "laser.py", "build", HERE / "speed.lsr", "--cores", "-o", f"{d}/a.c"], check=True, cwd=HERE)
        Path(d, "s.c").write_text(Path(d, "a.c").read_text() + (HERE / "main.c").read_text())
        sp.run(["clang", "-w", "-O3", "-mllvm", "-vectorize-slp=false", "-fno-builtin-memset", "-DNO_SLP", f"-I{R}", "-o", f"{d}/s", f"{d}/s.c"], check=True)
        sp.run(["rustc", "-O", "-C", "target-cpu=native", "-o", f"{d}/rs", HERE / "speed.rs"], check=True)

        def took(what):
            name, *args = what.split()
            t, said = sp.run([f"{d}/{name}", *args], capture_output=True, text=True, check=True).stdout.split()
            return float(t), said
        print("load", *os.getloadavg())
        for name, ours, theirs, most in PAIRS:
            got, end = [], time.time() + each
            while time.time() < end or len(got) < 5:
                order = [0, 1] if len(got) % 2 else [1, 0]
                two = {k: took((ours, theirs)[k]) for k in order}
                assert two[0][1] == two[1][1], f"{name}: another result, {two}"
                got.append((two[0][0], two[1][0]))
            q = [a / b for a, b in got]
            r = random.Random(1)
            mids = sorted(statistics.median(r.choices(q, k=len(q))) for _ in range(2000))
            low, high = mids[50], mids[1949]
            says = "" if most is None else f"at most {most}: {'yes' if high <= most else 'NO'}"
            print(f"{name:42} {statistics.median(a for a, _ in got) * 1e3:8.1f} ms {statistics.median(b for _, b in got) * 1e3:8.1f} ms  {statistics.median(q):.2f} ({low:.2f} to {high:.2f}), {len(q)} pairs  {says}", flush=True)


if __name__ == "__main__":
    main()
