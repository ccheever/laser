"""The rules of SPEC.md, as plainly as they can be said. Slow. Nobody who takes part sees this."""
import re

NUMBER, NAME = re.compile(rb"[0-9]{1,10}\Z"), re.compile(rb"[A-Za-z0-9_]{1,16}\Z")
SHAPES = {b"buy": "nmnq", b"sell": "nmnq", b"now": "nmsq", b"cancel": "n", b"change": "nnq", b"leave": "m", b"best": "", b"depth": "n", b"owner": "m"}


def run(text):
    out, rest, used, owners, clock = [], {}, {}, {}, 0      # rest: id -> [side, owner, price, qty, time]
    say = lambda *w: out.append(b" ".join(x if isinstance(x, bytes) else str(x).encode() for x in w) + b"\n")

    def match(i, side, owner, price, qty):
        while qty:
            others = [(-o[2] if o[0] == "buy" else o[2], o[4], k) for k, o in rest.items() if o[0] != side and (price is None or (o[2] <= price if side == "buy" else o[2] >= price))]
            if not others:
                break
            k = min(others)[2]
            o = rest[k]
            if o[1] == owner:
                say(b"cancelled", k, o[3])
                del rest[k]
                continue
            n = min(qty, o[3])
            say(b"trade", i, k, o[2], n)
            for who, way in (owner, side), (o[1], o[0]):
                x = owners[who]
                x[0 if way == "buy" else 1] += n
                x[2] += (-1 if way == "buy" else 1) * n * o[2]
            qty -= n
            o[3] -= n
            if not o[3]:
                del rest[k]
        return qty

    for line in text.split(b"\n"):
        w = [x for x in line.split(b" ") if x]
        if not w:
            continue
        if w[0] not in SHAPES:
            say(b"error command")
            continue
        shape, args = SHAPES[w[0]], []
        if len(w) != len(shape) + 1:
            say(b"error words")
            continue
        wrong = None
        for kind, x in zip(shape, w[1:]):
            if kind in "nq":
                if not NUMBER.match(x) or int(x) > 4294967295:
                    wrong = b"error number"
                    break
                args.append(int(x))
            elif kind == "m":
                if not NAME.match(x):
                    wrong = b"error name"
                    break
                args.append(x)
            else:
                if x not in (b"buy", b"sell"):
                    wrong = b"error side"
                    break
                args.append(x.decode())
        if not wrong and shape[-1:] == "q" and args[-1] == 0:
            wrong = b"error zero"
        if not wrong and w[0] in (b"buy", b"sell", b"now") and args[0] in used:
            wrong = b"error used"
        if not wrong and w[0] in (b"cancel", b"change") and args[0] not in rest:
            wrong = b"error unknown"
        if wrong:
            say(wrong)
            continue
        clock += 1
        if w[0] in (b"buy", b"sell", b"now"):
            i, owner, x, qty = args
            side, price = (x, None) if w[0] == b"now" else (w[0].decode(), x)
            used[i] = clock
            owners.setdefault(owner, [0, 0, 0])
            say(b"ok", i)
            left = match(i, side, owner, price, qty)
            if left and price is None:
                say(b"unfilled", i, left)
            elif left:
                rest[i] = [side, owner, price, left, clock]
        elif w[0] == b"cancel":
            say(b"cancelled", args[0], rest.pop(args[0])[3])
        elif w[0] == b"change":
            i, price, qty = args
            o = rest[i]
            say(b"changed", i)
            if price == o[2] and qty <= o[3]:
                o[3] = qty
            else:
                del rest[i]
                left = match(i, o[0], o[1], price, qty)
                if left:
                    rest[i] = [o[0], o[1], price, left, clock]
        elif w[0] == b"leave":
            mine = sorted((used[k], k) for k, o in rest.items() if o[1] == args[0])
            for _, k in mine:
                say(b"cancelled", k, rest.pop(k)[3])
            say(b"left", args[0], len(mine))
        elif w[0] == b"owner":
            say(b"owner", args[0], sum(o[1] == args[0] for o in rest.values()), *owners.get(args[0], (0, 0, 0)))
        else:
            levels = {"buy": {}, "sell": {}}
            for side, _, price, qty, _ in rest.values():
                x = levels[side].setdefault(price, [0, 0])
                x[0] += qty
                x[1] += 1
            if w[0] == b"best":
                ends = [max(levels["buy"], default=None), min(levels["sell"], default=None)]
                say(b"best", *[y for p, side in zip(ends, ("buy", "sell")) for y in ((b"-", b"-") if p is None else (p, levels[side][p][0]))])
            else:
                for side, mark in ("buy", b"B"), ("sell", b"S"):
                    for p in sorted(levels[side], reverse=side == "buy")[:args[0]]:
                        say(mark, p, *levels[side][p])
                say(b"end")
    return b"".join(out)
