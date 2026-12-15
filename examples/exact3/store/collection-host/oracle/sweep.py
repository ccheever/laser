"""Sample compiler mutations, require a clean baseline and account for survivors."""
import csv
import os
from pathlib import Path
import subprocess
import sys


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def summary(directory, units):
    allowed=rows(Path("mutation-survivors.tsv"))
    reasons={(r["file"],r["line"],r["was"],r["became"]):r["reason"] for r in allowed}
    report=["file\tseeded\trefused\tequivalent"]
    for path in units:
        log=(directory/(path.stem+".log")).read_text()
        faults=rows(directory/(path.stem+".tsv"))
        if "unchanged copy passed" not in log or f"{len(faults)} seeded," not in log:
            raise RuntimeError(log[-800:])
        refused=0
        for r in faults:
            if r["result"]=="refused":
                refused+=1
                continue
            key=(r["file"],r["line"],r["was"],r["became"])
            if r["result"]!="SURVIVED" or not reasons.get(key):
                raise ValueError(r)
        report.append(f"{path.name}\t{len(faults)}\t{refused}\t{len(faults)-refused}")
    return "\n".join(report)+"\n"


if __name__=="__main__":
    units=sorted(Path(".").glob("*.lsrk"))
    directory=Path(os.environ["TMPDIR"])/"collection-mutations"
    directory.mkdir(exist_ok=True)
    for path in units:
        print(path,flush=True)
        cmd=f"python3 -B oracle/mutation.py {path.stem}"
        if os.environ.get("LANE_ROOT"):
            cmd='. "$LANE_ROOT/lane-env.sh" && '+cmd
        out=directory/(path.stem+".tsv")
        out.unlink(missing_ok=True)
        with out.with_suffix(".log").open("w") as log:
            result=subprocess.run(["kmutate",path,"--root",".","--max","6","--seed","1",
                                   "--jobs","1","--timeout","180","--out",out,"--run",cmd],
                                  stdout=log,stderr=subprocess.STDOUT)
        if not out.exists():
            sys.exit(out.with_suffix(".log").read_text()[-800:])
        summary(directory,[path])
    report=summary(directory,units)
    print(report,end="")
    Path("mutation-sample.tsv").write_text(report)
