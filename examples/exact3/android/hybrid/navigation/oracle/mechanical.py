"""Reproduce the two sampled mechanical mutation sweeps."""
import csv
import shutil
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def check(root, work, fresh):
    results = {}
    for name in ("wire", "entries"):
        path = root / "navigation/oracle" / f"{name}.tsv"
        run = fresh or not path.is_file()
        if run:
            path = work / f"{name}.tsv"
            test = 'ulimit -t 18 && CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./navigation/check.sh replay'
            fast = test.removesuffix("replay") + "mutant"
            with TemporaryDirectory(dir=work) as tmp:
                for folder in ("lead","vendor","oracle","navigation"):
                    shutil.copytree(root / folder, Path(tmp) / folder)
                shared = Path(tmp) / "shared"
                shared.mkdir()
                for file in ("visits.lsrk", "visits_api.lsrk"):
                    shutil.copy2(root / "shared" / file, shared)
                for file in ("types.lsrk","GROUPS.tsv","check.sh"):
                    shutil.copy2(root / file, tmp)
                cmd = ["kmutate", f"navigation/{name}.lsrk", "--root", ".", "--fast", fast, "--run", test,
                       "--jobs","2","--max","40","--out",str(path)]
                print("+", *cmd, flush=True)
                subprocess.run(cmd, check=True, cwd=tmp)
        with path.open() as fp:
            trials = list(csv.DictReader(fp, delimiter="\t", quoting=csv.QUOTE_NONE))
        assert len(trials) == (40 if run else 64)
        source = (root / f"navigation/{name}.lsrk").read_text().splitlines()
        for row in trials:
            assert row["file"] == f"navigation/{name}.lsrk"
            assert source[int(row["line"])-1].strip() == row["source"]
            if row["result"] != "refused":
                raise RuntimeError(f"unexplained trial {row}")
        results[name] = dict(tried=len(trials), refused=len(trials),
                             source="kmutate" if run else "archived kmutate report")
    return results
