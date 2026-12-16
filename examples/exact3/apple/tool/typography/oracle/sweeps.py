"""The compact continuation has its own vectors and mutation budget."""
import csv, json, os, shutil, tempfile
from pathlib import Path
from collections import Counter
import sweep, runner_sweep

def survey(work):
    import providers
    root=Path.cwd()
    files=Path("order").read_text().splitlines()
    files.remove("runner.lsrk")
    files.remove("sizes.lsrk")
    source=providers.providers()+"\n".join(Path(n).read_text() for n in files)
    # Keep the two survey inputs disjoint, including their order files.
    with tempfile.TemporaryDirectory(dir=work) as folder:
        target=Path(folder)/"group"
        target.mkdir()
        (target/"oracle").mkdir()
        for f in files+["oracle/"+n for n in ["sweep.py","replay.py","providers.py","wasm.js",
                            "boundaries.lsrk","vectors.jsonl","probes.jsonl","sweep.json"]]:
            if Path(f).exists(): shutil.copyfile(f,target/f)
        (target/"order").write_text("".join(n+"\n" for n in files))
        # The dependency paths are already resolved in the original checkout.
        old=providers.providers
        prefix=old()
        try:
            os.chdir(target)
            providers.providers=lambda:prefix
            result=sweep.sweep(work,source)
        finally:
            providers.providers=old
            os.chdir(root)
        shutil.copyfile(target/"oracle/sweep.json","oracle/sweep.json")
    runner=runner_sweep.run(work)
    sizes=runner_sweep.run(work,"sizes")
    rows=[row for report in (result,runner,sizes) for group in report["files"].values() for row in group]
    assert set(result["files"])==set(files) and all(result["files"].values())
    counts=Counter(r["result"] for r in rows)
    def key(row):
        return tuple(row[k] for k in ("file","line","was","became"))
    reasons=list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
    assert all(r["reason"] for r in reasons)
    assert {key(r) for r in rows if r["result"]!="refused"}=={key(r) for r in reasons}
    assert all(r["result"] in ("refused","SURVIVED") for r in rows)
    print("kmutate",dict(counts),flush=True)
    return dict(command="./check.sh sweep",files=len(files)+2,counts=dict(counts),
                inputs=[result["identity"],runner["identity"],sizes["identity"]])

if __name__=="__main__": survey(Path(os.environ["TMPDIR"]))
