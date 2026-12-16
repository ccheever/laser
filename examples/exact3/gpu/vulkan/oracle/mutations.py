"""Rebuild each seeded change in isolation. Never count a timeout as a refusal."""
from pathlib import Path
import fault_run

# Each targeted fault must compile and fail an assertion.
FAULTS = [
    ("convert", "drop presentation copy", "flags=flags|5", "flags=flags|4"),
    ("convert", "buffer indirect", "flags=flags|256", "flags=flags|128"),
    ("convert", "format table", r"\x25\x2b", r"\x26\x2b"),
    ("timing", "ignore zero actual time", "if at==0: return gv_core_one", "if at==1: return gv_core_one"),
    ("timing", "unbounded timing queue", "if n==10:", "if n==11:"),
    ("timing", "expiry equality", "at>=q[p+2]", "at>q[p+2]"),
    ("slots", "miss fourth word", "row.d==item.d", "row.d==row.d"),
    ("slots", "map lower bound", "row.key<key", "row.key<=key"),
    ("profile", "allow missing robustness", "if (f&1)==0: return 15", "if (f&1)==0: return 0"),
    ("profile", "promotion boundary", "api>=GV_API13", "api>GV_API13"),
    ("profile", "omit probe", "tag: 12", "tag: 13"),
    ("profile", "display timing list", "paced!=0 and p[10]", "paced==0 and p[10]"),
    ("profile", "clamp ceiling", "bits>=0x41800000: return 16", "bits>=0x41800000: return 15"),
    ("profile", "capability bit", "p[24]!=0: caps=caps|8", "p[24]!=0: caps=caps|4"),
    ("profile", "refusal text", "lower requirements", "lower requirement"),
]

def targeted(s, records):
    refused = {}
    for stem in sorted({g for g, *_ in FAULTS}):
        edits = {name: (old,new) for g,name,old,new in FAULTS if g==stem}
        files = fault_run.original("core",stem,s)
        record = fault_run.explicit("core/"+stem,files,edits)
        if "files" in record:
            records[stem] = record
        assert record["results"].keys()==edits.keys()
        for name, row in record["results"].items():
            assert row["failed"]>0 and row["exit"]==1
            refused[name] = row["failed"]
    return refused


def campaigns():
    from sweeps import previous
    return {Path(name).stem: previous("core",Path(name).stem)
            for name in Path("core/join.txt").read_text().splitlines()}
