"""Use the published group order even while the storage ledger is empty."""
import csv, runpy
from pathlib import Path

MODULES = "projection paint grid_wire calculation insets validation wire_mask dimension".split()

def joined(c, report):
    import groups
    paths = []
    with open("GROUPS.tsv") as f:
        for row in csv.DictReader(f,delimiter="\t"):
            g=Path(row["group"])
            if g.name!="storage":
                with (g/"coverage.csv").open() as ledger:
                    assert sorted(row["paths"].split(","))==sorted(r["rust_path"] for r in csv.DictReader(ledger)),g
            files=groups.group_paths(g)
            paths.extend(str(p.with_suffix("")) for p in files)
            report[g.name]=dict(sources=list(map(str, files)))
    return c.production(paths)

def publish(body, dest):
    api = runpy.run_path("shared/vendor.py")["module"](body,MODULES)
    dest.write_text(api)
