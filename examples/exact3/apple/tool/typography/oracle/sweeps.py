"""The compact continuation has its own vectors and mutation budget."""
import json, os, shutil, tempfile
from pathlib import Path
from collections import Counter
import sweep, runner_sweep

def survey(work):
    import providers
    root=Path.cwd()
    files=Path("order").read_text().splitlines()
    files.remove("runner.lsrk")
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
    rows=[row for report in (result,runner) for group in report["files"].values() for row in group]
    assert set(result["files"])==set(files) and all(result["files"].values())
    counts=Counter(r["result"] for r in rows)
    print("kmutate",dict(counts),flush=True)
    return dict(command="./check.sh sweep",files=len(files)+1,counts=dict(counts),
                inputs=[result["identity"],runner["identity"]])

if __name__=="__main__": survey(Path(os.environ["TMPDIR"]))
