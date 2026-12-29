"""Is a library right? check.py LIBRARY [SCRIPTS] [SEED]: random scripts, and the answers of model.py. Each kind of script runs in a process of its own, so one that crashes only counts for itself."""
import ctypes
import random
import subprocess as sp
import sys

import model

WORDS = [b"buy", b"sell", b"now", b"cancel", b"change", b"leave", b"best", b"depth", b"owner"]
ODD = [b"", b"-1", b"4294967295", b"4294967296", b"9999999999", b"00000000012", b"0000000012", b"0", b"1x", b"\t5", b"5\r", b"a b", b"abcdefghijklmnop", b"abcdefghijklmnopq", b"na-me", b"_", b"\xc3\xa4", b"\x00", b"Buy", b"buy", b"sell", b"BUY"]


def script(r, kind):
    """`plain`: sensible commands. `tight`: few ids, owners and prices, so that all meet. `large`: the largest numbers. `noise`: with words in the wrong places. `bytes`: anything."""
    if kind == "bytes":
        return bytes(r.choice(b"buy sell \n0123 ax\r\t\x00\xff") for _ in range(r.randrange(200)))
    ids, names, prices = (12, 3, 4) if kind == "tight" else (200, 8, 30)
    lines, given, was = [], [0], {}
    for _ in range(r.randrange(1, 160)):
        n = lambda: b"%d" % (r.choice(given[-ids // 4:]) if r.random() < 0.9 else r.randrange(ids))        # one that is there, mostly
        name, price = b"u%d" % r.randrange(names), b"%d" % (r.choice([0, 1, 4294967294, 4294967295]) if kind == "large" else 100 + r.randrange(prices))
        qty, side = b"%d" % (r.choice([1, 4294967295, 4294967294, r.randrange(1 << 32)]) if kind == "large" else r.randrange(1 if r.random() < 0.95 else 0, 12)), r.choice([b"buy", b"sell"])
        what = r.choices(WORDS, [8, 8, 2, 3, 3, 0.7, 1, 1, 1])[0]
        new = given[-1] + r.randrange(1, 4) if r.random() < 0.95 else r.choice(given)
        if what in (b"buy", b"sell", b"now"):
            given.append(new)
        i = b"%d" % (new if kind != "large" else 4294967295 - new)
        w = [what, *{b"buy": [i, name, price, qty], b"sell": [i, name, price, qty], b"now": [i, name, side, qty], b"cancel": [n() if kind != "large" else b"%d" % (4294967295 - int(n()))], b"change": [n() if kind != "large" else b"%d" % (4294967295 - int(n())), price, qty], b"leave": [name], b"best": [], b"depth": [b"%d" % r.randrange(6)],
                     b"owner": [name]}[what]]
        if what in (b"buy", b"sell"):
            was[new] = i, price, qty
        if what == b"change" and r.random() < 0.6 and was:  # what it had at first, or little of it: does it keep its place?
            k = r.choice(list(was)[-9:])
            w = [what, was[k][0], was[k][1], was[k][2] if r.random() < 0.7 else b"1"]
        if kind == "noise" and r.random() < 0.4:
            k = r.randrange(len(w) + 1)
            w[k:k + r.randrange(2)] = [r.choice(ODD)]
        gap = b" " * r.randrange(1, 4) if kind == "noise" else b" "
        lines.append(b" " * (r.random() < 0.1) + gap.join(w) + b" " * (r.random() < 0.1))
    return b"\n".join(lines) + b"\n" * r.randrange(3)


def load(path):
    lib = ctypes.CDLL(path)
    lib.run.restype = ctypes.c_uint32
    lib.run.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_void_p, ctypes.c_uint32]

    def run(text, room):
        """Both buffers end where they end: what is written behind them is noticed."""
        out = ctypes.create_string_buffer(b"\xa5" * (room + 64), room + 64)
        n = lib.run(ctypes.c_char_p(text), len(text), out, room)
        if out.raw[room:] != b"\xa5" * 64:
            return n, b"written behind the end"
        return n, out.raw[:n] if n <= room else None
    return run


def one(path, kind, many, seed):
    run, r, bad = load(path), random.Random(f"{kind} {seed}"), 0
    for k in range(many):
        text = script(r, kind)
        want = model.run(text)
        room = len(want) if r.random() < 0.8 else r.randrange(len(want) + 1)
        n, got = run(text, room)
        if n != len(want) or got != (want if room >= len(want) else None):
            bad += 1
            if bad == 1:
                a, b = want.split(b"\n"), (got or b"").split(b"\n")
                at = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
                print(f"  first: script {k}, line {at + 1} of the answer: wanted {a[at:at + 1]}, got {b[at:at + 1]}, {len(want)} bytes against {n}", flush=True)
        print(f"= {k + 1} {bad}", flush=True)


def main(path, many=2000, seed=1):
    total = 0
    for kind in "plain", "tight", "large", "noise", "bytes":
        done = sp.run([sys.executable, "-B", __file__, "--one", path, kind, str(many), str(seed)], capture_output=True, text=True)
        rows = [x for x in done.stdout.splitlines() if x.startswith("= ")]
        ran, bad = map(int, rows[-1][2:].split()) if rows else (0, 0)
        died = done.returncode != 0
        total += bad + died
        print(f"{kind}: {bad} of {ran} wrong{f', then it died with {done.returncode}' if died else ''}", *[x for x in done.stdout.splitlines() if x.startswith("  ")], sep="\n")
    print(f"{total} wrong in all")
    return total > 0


if __name__ == "__main__":
    if sys.argv[1] == "--one":
        one(sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]))
    else:
        sys.exit(main(sys.argv[1], *map(int, sys.argv[2:])))
