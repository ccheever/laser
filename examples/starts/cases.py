"""Generate independent answers from mathematical rows and prefix effects."""
import itertools
import random
import struct
from collections import Counter

MASK = 2**64 - 1
END = 2**32 - 1
TYPES = {
    "carry": "QQQQ",
    "unfold": "Q",
    "compose": "QQQ",
    "solve": "IIQQQQ",
    "accumulate": "IQQ",
    "split": "Q",
    "partition": "Q",
}


def carry(d, u, x, y):
    n = len(d)
    if n % 4 or any(len(v) != n for v in (u, x, y)):
        return 0
    # Use completed output as the recurrence, one column at a time.
    for lane in range(4):
        for i in reversed(range(lane, n, 4)):
            successor = x[i + 4] if i + 4 < n else 0
            y[i] = successor & ~d[i]
            x[i] = u[i] | y[i]
    return 1


def unfold(x):
    if not x:
        return 1
    stop = next((i for i in range(1, len(x)) if x[i] == 0), len(x))
    x[:stop] = itertools.accumulate(x[:stop], int.__xor__)
    return int(stop == len(x))


def compose(s, x, y):
    if not s or not carry(s[:-1], s[1:], x, y):
        return 2
    return unfold(x)


def accumulate(index, value, bins):
    if len(index) != len(value):
        return MASK
    for i, (j, v) in enumerate(zip(index, value)):
        if j >= len(bins):
            return i
        bins[j] = (bins[j] + v) & MASK
    return len(index)


def split(x, k):
    # A valid split must give exactly the unsplit prefix result.
    return 2 if k >= len(x) else unfold(x)


def partition(x, k):
    if k > len(x):
        return 2
    n = min(k, len(x)-k)
    x[:n], x[k:k+n] = x[k:k+n], x[:n]
    return n+3


def packed(row):
    return sum(word << (64 * lane) for lane, word in enumerate(row))


def solve(g, e, d, u, x, y, limit):
    n = len(g)
    if (limit == MASK or n % 4 or len(e) % 2 or any(x) or any(y)
            or any(len(b) != n for b in (d, u, x, y))):
        return MASK
    targets = range(0, n, 4)
    rows = []
    cursor = 0
    for i in targets:
        a, b, lo, hi = g[i:i+4]
        normal = [j for j in (a, b) if j != END]
        if (lo != cursor or not lo <= hi <= len(e) or hi % 2
                or any(j not in targets for j in normal)):
            return MASK
        handlers = [(e[j], e[j+1]) for j in range(lo, hi, 2)]
        if any(h not in targets for h, _ in handlers):
            return MASK
        rows.append((i, normal, handlers, packed(d[i:i+4]), packed(u[i:i+4])))
        cursor = hi
    if cursor != len(e):
        return MASK
    # One arbitrary-precision integer per row. Snapshot both columns for
    # convergence, but read *current* successors before replacing a row.
    incoming = dict.fromkeys(targets, 0)
    after = incoming.copy()
    answer = 0
    for step in range(1, limit + 1):
        previous = incoming.copy(), after.copy()
        for i, normal, handlers, kill, uses in reversed(rows):
            bits = 0
            for offset in normal:
                bits |= incoming[offset]
            bits &= ~kill
            for offset, bit in handlers:
                bits |= incoming[offset] & ~(1 << bit if bit < 256 else 0)
            incoming[i], after[i] = bits | uses, bits
        if previous == (incoming, after):
            answer = step
            break
    for i in range(n):
        shift = 64 * (i % 4)
        x[i] = (incoming[i & ~3] >> shift) & MASK
        y[i] = (after[i & ~3] >> shift) & MASK
    return answer


def performance():
    rng = random.Random(49000)
    d, u = [[rng.getrandbits(64) for _ in range(1024)] for _ in range(2)]
    yield carry, (d, u, [91]*1024, [93]*1024)
    yield compose, ([3]+u, [91]*1024, [93]*1024)
    g, e = [], []
    for i in range(64):
        start = len(e)
        if i % 11 == 4:
            e.extend([4*(i-1), i])
        g.extend([4*(i-1) if i else END, 4*(i+1) if i%13==5 else END, start, len(e)])
    uses = [0]*256
    uses[0] = 1
    uses[6] = 1 << 63
    yield solve, (g, e, [0]*256, uses, [0]*256, [0]*256, 128)


def cases():
    yield from performance()
    rng = random.Random(49001)
    def words(n):
        return [rng.getrandbits(64) for _ in range(n)]

    for n in range(66):
        d, u = words(n), words(n)
        for longer in range(-1, 4):
            args = [d, u, words(n), words(n)]
            if longer >= 0:
                args[longer] = args[longer] + [MASK]
            yield carry, tuple(args)
        yield carry, ([0]*n, [MASK]*n, words(n), words(n))
        s = words(n+1)
        for k in range(n+1):
            yield compose, (s[:k] + [0]*(n+1-k), words(n), words(n))
        yield compose, (s, words(n), words(n+1))
    yield compose, ([], [], [])
    for n in range(8):
        for seq in itertools.product((0, 1, MASK), repeat=n):
            yield unfold, (list(seq),)
    for n in (0, 1, 2, 3, 7, 12, 33):
        for cut in [*range(n+2), END]:
            yield partition, (words(n), cut)
            yield split, (words(n), cut)
            for j in range(n):
                data = [MASK]*n
                data[j] = 0
                yield split, (data, cut)
    for n in (128, 1024):
        yield unfold, (words(n),)
        yield unfold, (words(n-2)+[0, 123],)
    for n in range(33):
        for size in (0, 1, 7, 30):
            keys = [rng.randrange(max(size, 1)) for _ in range(n)]
            vals = [MASK if i%2 else 3 for i in range(n)]
            for i in range(n+1):
                ix = keys.copy()
                if i < n:
                    ix[i] = size if i%2 else END
                yield accumulate, (ix, vals, [MASK]*size)
            yield accumulate, (keys, vals+[0], words(size))
    for height in (0, 1, 2, 3, 6, 13, 24):
        n = 4*height
        for pattern in range(20):
            g, e = [], []
            for i in range(0, n, 4):
                start = len(e)
                for _ in range(rng.randrange(4)):
                    e.extend([rng.randrange(0, n, 4),
                              rng.choice((0, 1, 63, 64, 129, 255, 256, END))])
                choices = [i, END, rng.randrange(0, n, 4)]
                g.extend([rng.choice(choices), rng.choice(choices), start, len(e)])
            d = [0]*n if pattern%3 == 0 else words(n)
            u = [0]*n if pattern%4 == 0 else words(n)
            if n:
                u[0] = 1
            args = (g, e, d, u, [0]*n, [0]*n)
            for limit in (0, 1, 2, 3, height+3, MASK-1, MASK):
                yield solve, (*args, limit)
            for slot in range(6):
                bad = list(args)
                bad[slot] = bad[slot] + [0]
                yield solve, (*bad, 2)
            if n:
                for slot, index, change in [(0,0,2), (0,1,n), (0,2,2), (0,3,1),
                                             (0,n-1,END), (4,n-1,1), (5,0,MASK)]:
                    bad = [s.copy() for s in args]
                    bad[slot][index] = change
                    yield solve, (*bad, 4)
                if e:
                    for target in (1, n, END):
                        yield solve, (g, [target]+e[1:], *args[2:], 3)


def write(path, overlap=False):
    counts = Counter()
    with path.open("wb") as out:
        for func, args in cases():
            if overlap and func != partition:
                continue
            name = func.__name__
            counts[name] += 1
            types = TYPES[name]
            parts = args[:len(types)]
            result = [a.copy() for a in parts]
            if overlap and 0 < args[-1] < len(args[0]):
                expected = MASK  # Rejection before any swap.
            else:
                expected = func(*result, *args[len(types):])
            limit = args[-1] if name in ("solve", "split", "partition") else 0
            out.write(struct.pack("<IIQQ", list(TYPES).index(name), counts[name], limit, expected))
            for t, before, after in zip(types, parts, result):
                assert len(before) == len(after) <= 1025
                out.write(struct.pack("<I", len(before)))
                for data in (before, after):
                    out.write(struct.pack("<"+t*len(data), *data))
    return counts
