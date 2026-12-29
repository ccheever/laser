"""How fast are libraries? speed.py ROUNDS LIBRARY …: a million commands of five kinds, all libraries in turn, in random order. Seconds of the processor, the middle of all rounds, and whether all gave the same answer."""
import random
import statistics
import sys
import time

from check import load


def texts(many=1_000_000):
    r = random.Random(5)
    side = lambda: r.choice(("buy", "sell"))

    def busy(prices, owners):
        """Orders around a price that wanders, a third is cancelled or changed."""
        out, at, live = [], 5000, []
        for i in range(many):
            x = r.random()
            if x < 0.66 or not live:
                s = side()
                at += r.choice((-1, 0, 1)) if prices > 1 else 0
                p = at + (-1 if s == "buy" else 1) * r.randrange(-2, prices) if prices > 1 else 5000
                out.append(f"{s} {i} u{r.randrange(owners)} {max(p, 0)} {r.randrange(1, 100)}")
                live.append(i)
            elif x < 0.85:
                out.append(f"cancel {live.pop(r.randrange(len(live)))}")
            elif x < 0.97:
                out.append(f"change {r.choice(live)} {max(at + r.randrange(-prices, prices), 0)} {r.randrange(1, 100)}")
            else:
                out.append(r.choice(("best", "depth 5", f"owner u{r.randrange(owners)}")))
        return "\n".join(out).encode()
    apart = [f"{'buy' if i % 2 else 'sell'} {i} u{i % 5000} {(1_000_000 - r.randrange(900_000)) if i % 2 else 1_000_001 + r.randrange(900_000)} {1 + i % 50}" for i in range(many // 2)]
    leave = [x for k in range(many // 20) for x in (*(f"sell {k * 18 + j} o{k % 20000} {5000 + (k * 7 + j) % 3000} 5" for j in range(18)), f"leave o{(k * 7919) % 20000}", "best")]
    return {"busy": busy(2000, 30000), "near": busy(8, 50), "one price": busy(1, 1000), "apart": "\n".join(apart + [f"cancel {i}" for i in r.sample(range(many // 2), many // 2)]).encode(), "leave": "\n".join(leave).encode()}


def main(rounds, paths, raw=None):
    runs = {p: load(p) for p in paths}
    raw and raw.write("kind,round,library,seconds,cpu\n")
    print(f"| | {' | '.join(paths)} |\n|---|{'---:|' * len(paths)}")
    for name, text in texts().items():
        times, answers = {p: [] for p in paths}, {}
        for k in range(rounds):
            for p in random.sample(paths, len(paths)):
                start, cpu = time.perf_counter(), time.process_time()
                got = runs[p](text, 1 << 27)
                times[p].append((time.process_time() - cpu, time.perf_counter() - start))
                raw and raw.write(f"{name},{k},{p},{times[p][-1][1]:.6f},{times[p][-1][0]:.6f}\n")
                answers[p] = hash(got)
        most = statistics.mode(answers.values())
        print(f"| {name} | " + " | ".join(f"{statistics.median(c for c, _ in times[p]):.3f}{'' if answers[p] == most else ' (another answer)'}" for p in paths) + " |", flush=True)


if __name__ == "__main__":
    to = sys.argv.index("--raw") if "--raw" in sys.argv else len(sys.argv)
    main(int(sys.argv[1]), sys.argv[2:to], open(sys.argv[to + 1], "w") if to < len(sys.argv) else None)
