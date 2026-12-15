"""Instrument a disposable copy of the emitted C to count steps functions."""
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parents[1]
names = set()
for file in (root / "sources.txt").read_text().split():
    names.update(re.findall(r"^(?:pub )?fn (cs_\w+)\(", (root / file).read_text(), re.M))

if sys.argv[1:] == ["check"]:
    hits = {l.split()[1] for l in Path("reach.log").read_text().splitlines() if l.startswith("hit ")}
    assert hits == names, sorted(names - hits)
    print(len(hits), "of", len(names), "group functions called by the native comparisons")
else:
    seen = set()
    with Path("reach.c").open("w") as out:
        print("#include <stdio.h>", file=out)
        for line in Path("abi/joined.c").read_text().splitlines():
            print(line, file=out)
            m = re.match(r"^(?:static )?uint32_t laser_(cs_\w+)\(.*\) \{$", line)
            if m and m[1] in names:
                seen.add(m[1])
                print('    static int hit;', file=out)
                print('    if (!hit++) fprintf(stderr,"hit ' + m[1] + r'\n");', file=out)
    assert seen == names, sorted(names - seen)
