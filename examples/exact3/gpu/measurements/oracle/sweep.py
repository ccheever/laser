"""Optional standalone mutation sampling. The regular gate uses fixed faults."""
import csv,subprocess
from pathlib import Path

def sweep(work):
    out=work/"sweep"
    out.mkdir(exist_ok=True)
    for name in sorted(Path(".").glob("*.lsrk")):
        if "fn " not in name.read_text(): continue
        group="fixture" if name.name in Path("fixture.order").read_text().split() else "judge"
        if name.stem in ("wide","admit","sessions","pages","evidence","chunks","wire_pages"): group=name.stem
        path=out/(name.stem+".tsv")
        command=["kmutate",name.name,"--seed","17","--max","3","--root",".",
                 "--run","python3 -B oracle/mutate.py "+group,"--out",str(path)]
        proc=subprocess.run(command)
        if not path.exists(): proc.check_returncode()
        rows=list(csv.DictReader(path.open(),delimiter="\t"))
        assert len(rows)==3
        for row in rows:
            if row["result"]=="refused": continue
            assert (row["result"],row["file"],row["line"],row["became"])in {("SURVIVED","chunks.lsrk","34","<="),("SURVIVED","manifests.lsrk","53","false"),("SURVIVED","text.lsrk","136","false")},row
    print("Saved mutation samples in",out)
