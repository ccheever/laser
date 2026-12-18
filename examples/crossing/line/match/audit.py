"""Does a spelling of each Gold word pass the region instruction parser?
Use linked.csv to check completeness and exact bytes including padding.
"""
from collections import Counter
import csv
import hashlib
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent


def alternatives(text):
    yield text
    for old, new in [("ldur", "ldr"), ("stur", "str"), ("b.cc", "b.lo"),
                     ("b.cs", "b.hs"), ("mov v", "ins v"), ("mov x", "umov x")]:
        if text.startswith(old):
            yield new + text[len(old):]
    if text.startswith("trn1 ") and text.endswith(".4s"):
        yield "perm " + text[5:] + ", [0 4 2 6], #trn1"
    mov = re.fullmatch(r"mov ([wx])(\d+), ([wx]\d+)", text)
    if mov:
        w, i, s = mov.groups()
        yield f"orr {w}{i}, {w}zr, {s}"


def instructions(text, name, length, digest):
    block = text.split(f"<{name}>:\n", 1)[1].split("\n\n", 1)[0]
    rows = re.findall(r"(?m)^([0-9a-f]+): ([0-9a-f]{8})\s+(.+)$", block)
    data = b"".join(int(w, 16).to_bytes(4, "little") for _, w, _ in rows)
    assert len(data) == length and hashlib.sha256(data).hexdigest() == digest
    start = int(rows[0][0], 16)
    for i, (address, word, line) in enumerate(rows):
        assert int(address, 16) == start + 4*i
        asm = " ".join(line.split("//")[0].split("<")[0].split())
        target = ""
        branch = re.search(r"0x([a-f0-9]+)$", asm)
        if branch and asm.split()[0] not in ("adr", "adrp"):
            offset = int(branch[1], 16) - start
            assert 0 <= offset < length and offset % 4 == 0
            target = str(offset // 4)
            asm = asm[:branch.start()] + "target"
        yield (name, str(4*i), word, target, asm)


def main():
    parser, dump = sys.argv[1:]
    text = Path(dump).read_text()
    entries = []
    with (HERE.parent / "mainrun/linked.csv").open() as stream:
        for row in csv.DictReader(stream):
            if row["exe"] == "first0" and row["symbol"].startswith("_gold_"):
                entries.extend(instructions(text, row["symbol"], int(row["bytes"]), row["sha256"]))
    assert len(entries) == 263
    request = "".join("\t".join((str(int(off)//4), w, target, *alternatives(asm))) + "\n"
                      for _, off, w, target, asm in entries)
    answers = subprocess.check_output([parser], text=True, input=request).splitlines()
    counts = Counter()
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(["symbol", "byte", "word", "target_index", "instruction", "match", "row_or_error"])
    assert len(entries) == len(answers)
    for entry, reply in zip(entries, answers):
        ok, detail = reply.split("\t", 1)
        counts[entry[0], ok] += 1
        output.writerow([*entry, ok, detail])
    print(counts, file=sys.stderr)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("run with assertions enabled")
    main()
