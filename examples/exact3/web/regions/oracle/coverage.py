import csv
from pathlib import Path
coverage=Path("coverage.csv")
rows=list(csv.reader(coverage.read_text().splitlines()))
claims={
    "literal_regions":("literal","path admission, access separation, opening, view and collisions. Rust retains plan shape checks"),
    "region_cold":("cold","SRI, verified URL, shared module and bridge. Rust retains settlement and materialization"),
    "region_drafts":("drafts","samples, decisions and navigation manifest. Rust retains publication and query rewriting"),
    "regions":("continuation","template and continuation edit engine. Rust retains plan walks, split and local delivery"),
    "eligibility":("eligibility","admission and router inspection. Rust retains reachability and control facts"),
    "loader":("loader","substitution and boot assembly. Rust retains generic JSON rows and diagnostic formatting"),
    "name_guards":("name_guards","wire guard recognizers, sparse merge and arm selection. Rust retains cache and VM evaluations"),
    "scalar_region":("scalar","script writer. Rust retains visibility, dependency collection and lowering")
}
for row in rows[1:]:
    name=Path(row[0]).stem
    if name in claims:
        file,note=claims[name]
        if Path(file+".lsrk").exists():
            row[3:]=["partial","2" if name=="loader" else "1",file+".lsrk bytes.lsrk",note]
with coverage.open("w") as f:
    csv.writer(f,lineterminator="\n").writerows(rows)
