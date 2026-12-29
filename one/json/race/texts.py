"""Makes the texts for race.c: texts.py FOLDER"""
import json, random, sys, pathlib
r, to = random.Random(20261223), pathlib.Path(sys.argv[1])
MB = 1 << 20
def until(make, size=MB, sep=","):
    out, n = [], 0
    while n < size:
        out.append(make(len(out))); n += len(out[-1].encode()) + 1
    return sep.join(out)
num = lambda: f"{r.uniform(-180, 180):.{r.choice([6, 9, 13, 15])}f}"
WORDS = "the of and to in is that for was with könnte straße été niño ほん 日本 語 привет мир שלום 🙂 🚀 data value quick brown fox jumps over lazy dog".split()
text = lambda n: " ".join(r.choice(WORDS) for _ in range(n))
s = lambda x: json.dumps(x, ensure_ascii=r.random() < 0.3)
def post(i):
    x = {"id": 10**15 + i * 7919, "text": text(r.randrange(5, 30)) + r.choice(["", "\n", ' "so" ', "\\"]), "user": {"name": text(2), "id": r.randrange(10**9), "verified": r.random() < 0.1, "url": None if r.random() < 0.5 else f"https://example.com/{i}/a"},
         "tags": [r.choice(WORDS) for _ in range(r.randrange(4))], "counts": {"likes": r.randrange(1000), "shares": r.randrange(100)}, "lang": r.choice(["en", "de", "ja"])}
    return json.dumps(x, ensure_ascii=r.random() < 0.3).replace(": ", r.choice([": ", ":"]))
rowtext = lambda i: json.dumps({"id": i, "price": r.randrange(10**6), "qty": r.randrange(100), "active": r.random() < 0.5, "name": f"item {i}", "group": r.choice("abcd"), "x": round(r.random(), 4), "y": None}, separators=(",", ":"))
put = lambda n, t: (to / n).write_bytes(t.encode())
put("numbers", '{"shape":[' + until(lambda i: "[" + ",".join(f"[{num()},{num()}]" for _ in range(20)) + "]") + "]}")
put("posts", "[\n" + until(post, sep=",\n") + "]\n")
put("rows", "[" + until(rowtext) + "]")
put("prose", "[" + until(lambda i: json.dumps(text(800), ensure_ascii=False)) + "]")
put("small", json.dumps({"kind": "move", "id": 48213, "from": {"x": 12.5, "y": 880}, "to": {"x": 77, "y": -3.25}, "keys": ["shift", "alt"], "note": "tab\tand \"quotes\"", "ok": True, "next": None, "at": "2026-12-23T06:14:00Z"}))
put("wide", "{" + ",".join(f'"member number {i * 7919 % 10007}":{i}' for i in range(10000)) + "}")
for f in sorted(to.iterdir()): print(f.name, f.stat().st_size, end="  ")
print()
