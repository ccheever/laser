"""Rings of functions that count how deep they are: python3 -B tests/deep.py [SEED] [RINGS] [--plant]

Each function of a random ring calls some others. Some of the calls take one from `left` (or add one to `deep`), others hand it on as it is. By how it is made each ring either comes to an end or has a
way around that nobody counts. `stops` has to say which, and name such a way. Where it says how much stack a ring takes, the ring runs on a stack of its own, and may not take more."""
import random
import re
import shutil
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
RUN = r"""
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
uint32_t go(const uint8_t *text, size_t len);
static uint8_t text[1 << 16];
static uint32_t got;
static void *run(void *x) { got += go(text, sizeof text); return 0; }
static void *none(void *x) { return 0; }
static size_t used(void *(*f)(void *)) {
    size_t size = 64 << 20, i = 0;
    uint8_t *p = mmap(0, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
    memset(p, 0xa5, size);
    pthread_attr_t a; pthread_t t;
    pthread_attr_init(&a); if (pthread_attr_setstack(&a, p, size) || pthread_create(&t, &a, f, 0)) abort();
    pthread_join(t, 0);
    while (i < size && p[i] == 0xa5) i++;
    munmap(p, size);
    return size - i;
}
int main(void) {
    size_t most = 0, least = used(none);
    for (int seed = 0; seed < 12; seed++) {
        srand(seed);
        for (size_t i = 0; i < sizeof text; i++) text[i] = seed ? rand() >> 7 : 0;
        size_t n = used(run); if (n > most) most = n;
    }
    printf("%zu %u\n", most - least, got); return 0;
}
"""


def ring(r):
    """The text, and a way around that isn't counted, if there is one."""
    n, most, down = r.choice([1, 2, 3, 6, 12, 25, 40]), r.choice([20, 100, 400, 999]), r.random() < .7
    order, name = r.sample(range(n), n), "left" if down else "deep"      # without a mistake what is handed on goes forward in this order
    calls = {i: {(i + 1) % n: None} for i in range(n)}
    for i in range(n):
        for _ in range(r.randrange(3)):
            calls[i][r.randrange(n)] = None
    for i in calls:
        for j in calls[i]:
            calls[i][j] = order[i] < order[j] and r.random() < .7      # is it handed on as it is?
    if r.random() < .4:                                     # a way around that nobody counts
        at = [r.randrange(n)]
        while (k := r.choice(list(calls[at[-1]]))) not in at:
            at.append(k)
        at = at[at.index(k):]
        for a, b in zip(at, [*at[1:], at[0]]):
            calls[a][b] = True
    left = set(range(n))
    while end := {i for i in left if not any(same and j in left for j, same in calls[i].items())}:
        left -= end
    L = [f"const MOST = {most}", "pub fn go(text: u8[]) -> u32:", "\tvar at: u32", f"\treturn f0(text, edit at, {'MOST' if down else 0})"]
    for i in range(n):
        size, some = r.choice([0, 0, 3, 40]), list(calls[i].items())
        L += [f"fn f{i}(text: u8[], edit at: u32, {name}: u32) -> u32:", f"\tneeds {name} <= MOST", f"\tif {name} == {0 if down else 'MOST'} or at >= text.len: return 1"]
        L += [f"\tvar a: u64[{size}]", f"\ta[at % {size}] = {name}"] * bool(size)
        L += ["\tlet c = text[at]", "\tat += 1", f"\tmatch c % {len(some) + 1}:"]
        L += [f"\t\t{k}: return f{j}(text, edit at, {name}{'' if same else ' - 1' if down else ' + 1'}) *% 31 +% " + (f"u32(a[at % {size}] & 255)" if size else "at") for k, (j, same) in enumerate(some)]
        L += [f"\t\t_: return f{some[0][0]}(text, edit at, {name}{'' if some[0][1] else ' - 1' if down else ' + 1'}) ^ " + (f"u32(a[(at + 1) % {size}] & 255)" if size else "at")]
    reach, todo = {0}, [0]
    while todo:
        more = calls[todo.pop()].keys() - reach
        reach |= more
        todo += more
    return "\n".join(L) + "\n", bool(left), {(a, b) for a in calls for b, same in calls[a].items() if same}, n, [(a, b) for a in calls for b in calls[a]]


def wrong(seed, tool):
    text, endless, same, n, calls = ring(random.Random(seed))
    with tempfile.TemporaryDirectory() as d:
        Path(d, "a.lsrr").write_text(text)
        done = sp.run([sys.executable, "-B", tool, "stops", "a.lsrr", "--seconds", "60"], cwd=d, capture_output=True, text=True)
        out = done.stdout + done.stderr
        ended = "within 1000" not in out and "1000 calls" not in out
        if ended == endless:
            return f"seed {seed}: {n} functions, and {'nobody counts one way around' if endless else 'each way around is counted'}, but\n{out[-900:]}", 0
        if endless and all((a, b) in same for a, b in calls):
            return "", 0                                    # nothing is counted anywhere, so there is nothing to say
        if endless:
            way = re.search(r"^    `(?:left|deep)` stays as it is from (.*)", out, re.M)
            steps = re.findall(r"f(\d+) to f(\d+) \(", way[1]) if way else []
            fine = steps and all((int(a), int(b)) in same for a, b in steps) and all(steps[k][1] == steps[(k + 1) % len(steps)][0] for k in range(len(steps)))
            return "" if fine else f"seed {seed}: no way around is named, or none that there is\n{out[-900:]}", 0
        said = re.search(r"take at most (\d+) KB of stack", out)
        if not said:
            return f"seed {seed}: it ends, and nobody says how much stack it takes\n{out[-900:]}", 0
        Path(d, "run.c").write_text(RUN)
        sp.run([sys.executable, "-B", tool, "build", "a.lsrr", "-o", "a.o"], cwd=d, check=True, capture_output=True)
        sp.run(["clang", "-w", "-O2", "run.c", "a.o", "-o", "run"], cwd=d, check=True)
        took = int(sp.run([Path(d, "run")], capture_output=True, text=True, check=True).stdout.split()[0])
        return "" if took <= int(said[1]) * 1024 else f"seed {seed}: it says {said[1]} KB of stack, and takes {took} bytes", took / int(said[1]) / 1024


def main():
    words = [x for x in sys.argv[1:] if x[0] != "-"]
    seed, count = int((words + [1])[0]), int(words[1]) if len(words) > 1 else 12
    if "--plant" not in sys.argv:
        got = [wrong(s, HERE.parent / "laser.py") for s in range(seed, seed + count)]
        shares = sorted(x for _, x in got if x)
        print("\n".join(b for b, _ in got if b) or f"{count} rings: `stops` knows which end, and says enough stack" + (f". They take {shares[0]:.2f} to {shares[-1]:.2f} of it, half of them {shares[len(shares) // 2]:.2f} or more" if shares else ""))
        return any(b for b, _ in got)
    missed = 0
    for name, file, old, new in (("a call that hands it on is one that moves it", "stops.py", 'if "0" not in ways and way not in ways:', 'if "0" not in ways and way not in ways and way + "=" not in ways:'),
                                 ("a ring takes only what its largest function takes", "stops.py", "known[n] = weigh(n) + max(", "known[n] = max(weigh(n), "),
                                 ("half as deep as it says", "stops.py", "    return min([DEEP, *said])", "    return min([DEEP, *said]) // 2")):
        with tempfile.TemporaryDirectory() as d:
            copy = Path(d, "r")
            shutil.copytree(HERE.parent, copy, ignore=shutil.ignore_patterns("tests", "blocks", "__pycache__"))
            text = (copy / file).read_text()
            assert text.count(old) == 1, old
            text = text.replace(old, new)
            (copy / file).write_text(text.replace("max(weigh(n), max(map(far, on.get(n, ())), default=0)", "max(weigh(n), max(map(far, on.get(n, ())), default=0))") if "max(weigh(n), " in new and "max(weigh(n), max(map" in text else text)
            found = next((s for s in range(seed, seed + 4 * count) if wrong(s, copy / "laser.py")[0]), None)
        print(f"{name}: {'NOT FOUND' if found is None else f'found with seed {found}'}")
        missed += found is None
    return bool(missed)


if __name__ == "__main__":
    sys.exit(main())
