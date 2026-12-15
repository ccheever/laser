"""Reapply a surviving change to a named test, without unrelated edits."""
import csv
from pathlib import Path
import re


def retest(file, cases):
    # The tool records the line but no column. Exercise every matching
    # token on a line with multiple possible positions.
    src = Path(file+".lsrk").read_text().splitlines()
    with Path("mutation-survivors.tsv").open() as f:
        same = {(r["file"],int(r["line"]),r["was"],r["became"])
                for r in csv.DictReader(f, delimiter="\t")}
    with Path("oracle/km/"+file+".tsv").open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    tested = set()
    for row in rows:
        number = int(row["line"])
        a, b = row["was"], row["became"]
        if row["result"]=="refused" or (row["file"],number,a,b) in same:
            continue
        test = cases[number]
        if isinstance(test,dict):
            test = test[(a,b)]
        # A shared XML text-run helper moved some lines after sampling.
        if src[number-1].strip()!=row["source"].strip():
            number, = [i for i,l in enumerate(src,1) if l.strip()==row["source"].strip()]
        line = src[number-1]
        function = next(re.search(r"fn (\w+)",l)[1] for l in reversed(src[:number])
                        if re.match(r"(pub )?fn ",l))
        assert a in line
        for match in re.finditer(re.escape(a),line):
            edited = line[:match.start()]+b+line[match.end():]
            edit = function, line, edited, test
            if edit not in tested:
                tested.add(edit)
                yield edit


def regressions():
    yield from retest("text",dict.fromkeys([2,13,15,23,32,37],"byte_edges"))
    yield from retest("attribute", {
        17:"prop_1",38:"row_selection",41:"row_selection",42:"row_selection",
        47:"row_selection",69:"row_selection",70:"row_selection",82:"prop_13",
        83:"prop_15",85:"prop_15",104:"row_selection",122:"row_storage",
        153:"row_storage",159:"row_storage",183:"row_storage",
    })
    yield from retest("natural",dict.fromkeys([4,37,54,72,93,94,104,131],"size_edges"))
    yield from retest("cascade",{13:"merge_sheet",15:"merge_full",86:"merge_sheet"})
    yield from retest("values",dict.fromkeys([40,64,86,87,102,105,150,161,182],"font_edges"))
    yield from retest("lower",{
        **dict.fromkeys([29,44,70,108,139,214],"tree_edges"),
        **dict.fromkeys([229,231,232,236],"island_absence"),
    })
    yield from retest("css",{
        **dict.fromkeys([25,51,76,100,376,385],"css_edges"),
        **dict.fromkeys([185,222,299,301,319],"css_buckets"),
    })
