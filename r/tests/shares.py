"""Threads of C with the words of one/control/ring: python3 -B tests/shares.py [STEPS]. Nothing may be lost, once as shipped and once under ThreadSanitizer. What the producer has
written into plain memory before it says so has to be there for the consumer, and with an ordering that is too weak ThreadSanitizer has to notice.

And words in random records: the prover says which may begin where they can't be changed in one step, and no other may stop when it runs."""
import os, random, re, subprocess as sp, sys, tempfile
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
RING = HERE.parent.parent / "one/control/ring/ring.lsr"
DRIVER = """
#include <pthread.h>
#define put DOOR(put)
#define take DOOR(take)
#define count DOOR(count)
#define better DOOR(better)
#define count_to DOOR(count_to)
#include <stdio.h>
enum { ROOM = 1024, HANDS = 8 };
static T_Ring ring __attribute__((aligned(128)));
static u64 steps, counted, limited, plain[ROOM * 2], won[HANDS]; static u32 best_;      // `plain` is memory of C that a number in the ring gives away
static void *puts_(void *_) {
    for (u64 i = 0; i < steps; i++) { u64 at = i % (ROOM * 2); if (i >= ROOM * 2) while (__atomic_load_n(&counted, __ATOMIC_ACQUIRE) + ROOM * 2 <= i) sched_yield(); plain[at] = i * 7; while (!put(&ring, i)) sched_yield(); }
    return 0;
}
static void *takes_(void *_) {
    for (u64 i = 0, x; i < steps; i++) { while (!take(&ring, &x)) sched_yield(); if (x != i || plain[i % (ROOM * 2)] != i * 7) { printf("%llu came instead of %llu\\n", x, i); exit(1); } __atomic_store_n(&counted, i + 1, __ATOMIC_RELEASE); }
    return 0;
}
static u64 all;
static void *counts_(void *k) {
    for (u64 i = 0; i < steps / HANDS; i++) count(&all), better(&best_, (u32)(i * 2654435761u) >> 1);
    while (count_to(&limited, steps / 10)) won[(size_t)k]++;
    return 0;
}
int main(int c, char **v) {
    steps = atoll(v[1]);
    pthread_t a, b, h[HANDS]; void *was;
    pthread_create(&a, 0, puts_, 0), pthread_create(&b, 0, takes_, 0), pthread_join(a, &was), pthread_join(b, &was);
    for (size_t k = 0; k < HANDS; k++) pthread_create(&h[k], 0, counts_, (void *)k);
    u64 sum = 0; u32 most = 0;
    for (int k = 0; k < HANDS; k++) pthread_join(h[k], &was), sum += won[k];
    for (u64 i = 0; i < steps / HANDS; i++) if ((u32)(i * 2654435761u) >> 1 > most) most = (u32)(i * 2654435761u) >> 1;
    if (all != steps / HANDS * HANDS || sum != steps / 10 || limited != steps / 10 || best_ != most) return printf("%llu %llu %llu %u %u\\n", all, sum, limited, best_, most), 1;
    return 0;
}
"""


def run(text, steps, *flags):
    with tempfile.TemporaryDirectory() as d:
        Path(d, "ring.lsr").write_text(text)
        sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", "ring.lsr", "-o", "ring.c"], cwd=d, check=True)
        Path(d, "all.c").write_text("#include <sched.h>\n#include <stdlib.h>\n" + Path(d, "ring.c").read_text() + DRIVER)
        sp.run(["clang", "-w", "-O2", *NO_SLP, *flags, f"-I{HERE.parent}", "-o", "all", "all.c"], cwd=d, check=True)
        got = sp.run(["./all", str(steps)], cwd=d, capture_output=True, text=True, env={**os.environ, "TSAN_OPTIONS": "symbolize=0"})     # nobody needs names here, and what looks them up sometimes hangs
        return (got.stdout + got.stderr)[:600] if got.returncode or "WARNING" in got.stderr else ""


def lies(r):
    """Records with words in them, and a function for each way to one. In a record of nothing but words these lie side by side, and next to a list C leaves gaps."""
    words, text, ways = {"u8": 1, "u16": 2, "u32": 4, "u64": 8}, [], {}
    give = {}
    for k in range(6):
        parts, ways[k] = [], []
        for f in range(r.randrange(1, 5)):
            t, n = r.choice([*words] + [f"R{x}" for x in range(k)] * 2), r.choice([0, 0, 2, 3])
            parts.append(f"\tf{f}: {t}" + f"[{n}]" * bool(n))
            here = f".f{f}" + "[1]" * bool(n)
            ways[k] += [(here, t)] if t in words else [(here + w, x) for w, x in ways[int(t[1:])]]
        if r.random() < .25:
            parts.insert(r.randrange(len(parts) + 1), "\tlist: u8[+]")
        give[k] = "take(edit r)" if any("list" in p or (m := re.search(r": R(\d)", p)) and give[int(m[1])] != "r" for p in parts) else "r"
        text.append(f"record R{k}:\n" + "\n".join(parts))
    text += [f"fn step_{t}(shared x: {t}): x.store(1)" for t in words]
    some = [(k, w, t) for k in ways for w, t in ways[k] if t != "u8"]
    for i, (k, w, t) in enumerate(r.sample(some, min(len(some), 14))):
        text.append(f"fn own{i}():\n\tvar r: R{k}\n\tstep_{t}(shared r{w})")
        text.append(f"fn list{i}():\n\tvar rs: R{k}[+]\n\tfor _ in 0..<2:\n\t\tvar r: R{k}\n\t\trs.add({give[k]})\n\tstep_{t}(shared rs[1]{w})")
        text.append(f"fn lent{i}():\n\tvar r: R{k}\n\tby{i}(edit r)\nfn by{i}(edit r: R{k}): step_{t}(shared r{w})")
    return "\n".join(text) + "\n"


def places(seed):
    text = lies(random.Random(seed))
    names = re.findall(r"fn ((?:own|list|lent)\d+)", text)
    with tempfile.TemporaryDirectory() as d:
        Path(d, "p.lsr").write_text(text + "".join(f"law {n}_runs(): {n}()\n" for n in names))
        laser = lambda what: sp.run([sys.executable, "-B", HERE.parent / "laser.py", what, "p.lsr"], cwd=d, capture_output=True, text=True)
        said, ran = laser("stops"), laser("ask")
    listed = {n.replace("by", "lent") for n in re.findall(r"^p\.lsr:\d+ (\w+): \d+ of", said.stdout, re.M)}
    stop = set(re.findall(r"^(\w+)_runs: there is no such element", ran.stdout, re.M))
    if "fail no check" not in said.stdout or ran.stdout.count("_runs: ") != len(names):
        return f"no answer for seed {seed}: {(said.stdout + said.stderr + ran.stdout + ran.stderr)[-600:]}", 0, 0
    bad = [n for n in names if n in stop and n not in listed]
    return f"seed {seed}: {', '.join(bad)} stopped, and the prover doesn't say so\n{text}" if bad else "", len(stop), len(names) - len(listed & set(names))


def main():
    if sys.argv[1:2] == ["places"]:
        got = [places(int(x)) for x in sys.argv[2:] or range(4)]
        bad = "\n".join(b for b, _, _ in got if b)
        print(bad or f"{sum(x for _, x, _ in got)} stopped and were listed, and {sum(x for _, _, x in got)} can't stop")
        return bool(bad)
    text, steps, races = RING.read_text(), int(sys.argv[1]) if sys.argv[1:] else 300000, ("-g", "-fsanitize=thread")
    bad = run(text, steps) or run(text, steps, *races)
    if not bad:
        weak = text.replace("r.tail.store(tail +% 1, handoff)", "r.tail.store(tail +% 1, relaxed)")
        assert weak != text
        bad = "" if "data race" in run(weak, 20000, *races) else "nobody notices an ordering that is too weak"
    print(bad or f"{steps} steps lose nothing, there is no race, and an ordering that is too weak is noticed")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
