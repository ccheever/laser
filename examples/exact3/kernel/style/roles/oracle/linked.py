"""Use the lead's production source order and shared API generator."""
from pathlib import Path
import csv, os, runpy, sys
sys.path.insert(0,str(Path("oracle").resolve()))
import check as c, groups
from focus import focus
here=Path("roles/oracle")
base=runpy.run_path(str(here/"run.py"))
tests=base["tests"]

def production():
    # The shared generator also audits ledgers, including unrelated groups.
    # Read exactly its module list independently so a missing ledger cannot
    # suppress an available K provider.
    with open("GROUPS.tsv") as stream:
        modules=[str(p.with_suffix("")) for row in csv.DictReader(stream,delimiter="\t")
                 for p in groups.group_paths(Path(row["group"]))]
    return c.production(modules)

def code():
    body=production()
    api=runpy.run_path("shared/vendor.py")["module"](body,["paint","role_sheet","insets","projection","wide_values"])
    path=c.target/"roles/api.lsrk"
    path.parent.mkdir(exist_ok=True,parents=True)
    path.write_text(api)
    main=c.source([str(p.with_suffix("")) for p in groups.group_paths(Path("roles"))])
    assert body.count(main)==1
    result=focus(body,main,tests())
    groups.declared(result)
    return result
