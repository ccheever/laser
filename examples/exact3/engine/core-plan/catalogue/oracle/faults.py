"""Reproduce the fixed seed in an isolated copy including all K dependencies."""
import csv,os,subprocess
from pathlib import Path

def mutations(work,evidence):
    env=dict(os.environ, CP_TYPES=str(Path("../types.lsrk").resolve()))
    failures=[]
    rows=[]
    build_files=["generator.lsrk","build.lsrk","admission.lsrk","diagnostics.lsrk","rules.lsrk"]
    for src in build_files+[s for s in Path("join.txt").read_text().splitlines() if s not in build_files]:
        log=work/(src+".tsv")
        log.unlink(missing_ok=True)
        args=["kmutate",src,"--jobs","2","--root",".","--run","python3 -B oracle/mutate.py","--seed","71","--max","6","--out",str(log)]
        p=subprocess.run(args,env=env,capture_output=True,text=True)
        print((p.stdout+p.stderr)[:600],flush=True)
        if not log.is_file():
            raise RuntimeError("mutation baseline failed for "+src)
        with log.open() as f:
            report=list(csv.DictReader(f,delimiter="\t"))
        failed=[r for r in report if r["result"]!="refused"]
        evidence["rungs"]["2"].append(dict(command=" ".join(args[:-1]+["<scratch>/"+log.name]),seed=71,exit=p.returncode,
                faults=[dict(line=int(r["line"]),before=r["was"],after=r["became"],result=r["result"]) for r in report],
                seeded=len(report),refused_count=len(report)-len(failed),mutation_refused=not failed and bool(report)))
        if not report or failed or p.returncode: failures.append(src)
        rows.extend(report)
    from bypass import bypass
    evidence["bypasses"]=bypass(work,evidence)
    if failures: raise RuntimeError("unresolved mutations "+str(failures))
    return len(rows)
