"""Scripts with many different prices, which ../check.py never makes: wide.py LIBRARY [SCRIPTS] [SEED]. The first four were made by hand by whoever built `doubt --ran` (LLP 0068.038.003), to show what check.py overlooks."""
import random, sys, time
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import check, model
rows = lambda *xs: "\n".join(" ".join(map(str, x)) for x in xs).encode() + b"\n"
M, many = 4294967295, range(1, 201)
high = rows(*[("buy", i, "a", i, 1) for i in many], *[("sell", 200 + i, "a", 200 + i, 1) for i in many], ("depth", 200),
            *[x for i in many for x in (("cancel", 201 - i), ("best",), ("depth", 1))], *[x for i in many for x in (("cancel", 200 + i), ("best",), ("depth", 1))])
walk = rows(("buy", 1, "a", 1, 1), ("buy", 100, "a", 100, 1), ("buy", 200, "a", 200, 1), *[("change", 1, i, 1) for i in range(2, 200)], ("best",), ("depth", 9))
nine = rows(("buy", 100000000, "a", 1, 1))
cash = rows(("sell", 1, "a", M, M), ("buy", 2, "b", M, M), ("sell", 3, "a", M, 2), ("buy", 4, "b", M, 2), ("sell", 5, "a", 1, 1), ("buy", 6, "b", 1, 1), ("owner", "a"))

def wide(r):
    prices, names, spread = r.choice([80, 300, 1000, 5000]), r.choice([3, 50, 400]), r.choice([1, 1, 7, 100003, 800000])
    out, last, live = [], 0, []
    for _ in range(r.choice([400, 1500, 4000])):
        what = r.choices(["add", "now", "cancel", "change", "leave", "best", "depth", "owner"], [16, 1, 5, 3, 0.05, 2, 0.3, 1])[0]
        side = r.choice(["buy", "sell"])
        half = prices // 2
        # buyers mostly below the middle and sellers above it, so that many prices stay on both sides
        price = max(0, (r.randrange(half + 3) if (side == "buy") == (r.random() < 0.97) else half - 3 + r.randrange(half + 3))) * spread
        price = min(price, 4294967295)
        if what in ("add", "now"):
            last += r.randrange(1, 4)
            out.append((side, last, f"u{r.randrange(names)}", price, r.randrange(1, 30)) if what == "add" else ("now", last, f"u{r.randrange(names)}", side, r.randrange(1, 200)))
            live.append(last)
        elif what in ("cancel", "change") and live:
            i = r.choice(live[-3000:])
            out.append((what, i) if what == "cancel" else (what, i, price, r.randrange(1, 30)))
        elif what == "leave": out.append((what, f"u{r.randrange(names)}"))
        elif what == "best": out.append((what,))
        elif what == "depth": out.append((what, r.choice([1, 5, 100, 6000])))
        elif what == "owner": out.append((what, f"u{r.randrange(names)}"))
    return rows(*out)

run = check.load(sys.argv[1])
bad = 0
texts = [("high", high), ("walk", walk), ("nine", nine), ("cash", cash)] + [(f"wide{k}", None) for k in range(int(sys.argv[2]) if len(sys.argv) > 2 else 40)]
r = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
for name, text in texts:
    text = text or wide(r)
    want = model.run(text)
    if run(text, len(want)) != (len(want), want):
        bad += 1; print("  wrong:", name)
print(f"{sys.argv[1].split('/')[-1]}: {len(texts)} scripts, {bad} wrong")
