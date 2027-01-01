"""One field more, which nobody reads, in the record that most functions of a program are given. How many questions are new?
Where the record is made with all its fields, the new one is added. The functions that do that don't count.

    python3 -B one/meets/field.py PROGRAM.lsr ..."""
import re
import shutil
import sys
import tempfile
import zlib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from cut import cut
from questions import questions


def shared(text):
    """The record that stands in the heads of the most functions, or in a record that does."""
    records = {m[1]: m[0] for m in re.finditer(r"^(?:pub )?record (\w+)[^:\n]*:[ \t]*(?://.*)?\n(?:[ \t]+.*\n|\n)+", text, re.M)}
    heads = re.findall(r"^(?:pub )?fn .*", text, re.M)
    holds = {n: {m for m in records if m == n or re.search(rf"\b{n}\b", records[m])} for n in records}
    return sorted(((sum(any(re.search(rf"\b{m}\b", h) for m in holds[n]) for h in heads), n) for n in records), reverse=True), records, len(heads)


def one(path):
    path = Path(path).resolve()
    ranked, records, heads = shared(path.read_text())
    try:
        base = questions(path, 1)
    except SystemExit:
        return f"{path.name}: today's compiler refuses it as it is", [0, 0], 0
    for many, name in ranked[:3]:
        with tempfile.TemporaryDirectory() as d:
            for f in path.parent.glob("*.lsr"):
                shutil.copy(f, d)
            old = records[name].rstrip("\n")
            tab = re.search(r"\n([ \t]+)\w", old)[1]
            new = Path(d) / path.name
            text = path.read_text().replace(old, f"{old}\n{tab}nobody_reads_this: u32", 1)
            made = re.compile(rf"(?<![\w.]){name}\((?=\w+:)")
            new.write_text(made.sub(f"{name}(nobody_reads_this: 0, ", text))
            try:
                got = questions(new, 1)
            except SystemExit:
                continue
        text = lambda q: {n: zlib.decompress(z).decode() for n, z in q.items()}
        a, b = text(base), text(got)
        by_hand = {m[1] for m in re.finditer(r"^(?:pub )?fn (\w+).*\n(?:[ \t]+.*\n|\n)*", path.read_text(), re.M) if made.search(m[0])}
        news = [len({n for n, t in b.items() if k(t) not in {k(x) for x in a.values()}} - by_hand) for k in (str, cut)]
        return f"{path.parent.parent.name}/{path.parent.name}/{path.name}: {name} is in the heads of {many} of {heads} functions. New of {len(b)} questions: {news[0]} as today, {news[1]} cut", news, len(b)
    return f"{path}: no record takes one field more", [0, 0], 0


if __name__ == "__main__":
    with ProcessPoolExecutor(4) as pool:
        got = list(pool.map(one, sys.argv[1:]))
    for line, *_ in got:
        print(line)
    n = sum(m for *_, m in got)
    print(f"all: {sum(x[0] for _, x, _ in got)} as today and {sum(x[1] for _, x, _ in got)} cut, of {n}")
