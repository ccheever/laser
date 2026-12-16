"""Refuse targeted faults using only unchanged test bodies, with a full fallback."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
from replay_result import complete
from subset import declarations, subset, WORD


def digest(blob):
    return hashlib.sha256(blob).hexdigest()


def inputs(source,tests):
    paths={Path(name) for name in Path("sources.order").read_text().splitlines() if name}
    paths.update(Path("vendor").rglob("*.lsrk"))
    paths.update(Path("../shared").glob("*.lsrk"))
    paths.update(Path(name) for name in ("sources.order","../types.lsrk","../oracle/replay_result.py",
        "oracle/seeds.tsv","oracle/witness.tsv","oracle/vectors.jsonl","oracle/replay.lsrk","oracle/restore.lsrk"))
    paths.update(Path("oracle").glob("*.py"))
    return dict(compiler_pin=os.environ["K_PIN"],source=digest(source.encode()),tests=digest(tests.encode()),
                files={str(p):digest(p.read_bytes()) for p in sorted(paths)})


def impacted(items,name):
    used={name}
    while True:
        before=len(used)
        for key,body in items.items():
            if key not in used and not key.startswith("test_") and used.intersection(WORD.findall(body)):
                used.add(key)
        if len(used)==before:
            return used


def check(dest,source,tests,report):
    seeds=Path("oracle/seeds.tsv").read_text().rstrip("\n").split("\n")
    key=inputs(source,tests)
    record=Path("oracle/seeded.json")
    if record.exists():
        prior=json.loads(record.read_text())
        if prior["inputs"]==key and [x["seed"] for x in prior["refused"]]==seeds:
            report.update(rejected=seeds,seeded_sha256=digest(record.read_bytes()))
            print("Verified unchanged seed inputs",len(seeds),flush=True)
            return
    support,marker,owned=source.partition("// Session edit implementation")
    assert marker and seeds and len(set(seeds))==len(seeds)
    items=declarations(owned+"\n"+tests)
    groups={}
    for i,seed in enumerate(seeds):
        old,new=seed.split("\t")
        name=next(k for k,v in items.items() if old in v)
        assert old in owned and old!=new,seed
        groups.setdefault(name,[]).append((i,seed,old,new))
    # A previous failing test can locate a smaller control. A name is
    # only a hint. Run the current, unchanged body on both programs.
    witnesses={}
    for line in Path("oracle/witness.tsv").read_text().splitlines():
        seed,case=line.rsplit("\t",1)
        assert seed in seeds and seed not in witnesses and case.startswith("test_")
        witnesses[seed]=case
    def run(path,program):
        path.write_text(program)
        result=subprocess.run([os.environ["LASER"],"test",path.name,"--json"],cwd=dest,text=True,capture_output=True)
        stats=complete(json.loads(result.stdout),path.name)
        assert not stats["fuel_exhausted"]
        assert stats["passed"]+stats["failed"]==program.count("pub fn test_")
        assert result.returncode==int(stats["failed"]!=0)
        return stats
    def sweep(entry):
        name,group=entry
        reached=impacted(items,name)
        cases={k:v for k,v in items.items() if k.startswith("test_") and reached.intersection(WORD.findall(v))}
        preferred={witnesses.get(seed) for _,seed,_,_ in group}
        if preferred<=cases.keys():
            cases={k:v for k,v in cases.items() if k in preferred}
        selected="".join(cases.values())
        helpers="".join(v for k,v in declarations(tests).items() if not k.startswith("test_"))
        small=None
        if selected:
            program=subset(source,helpers+selected)
            path=dest/f"control_{name}.lsrk"
            try:
                if run(path,program)["ok"]:
                    small=program
            except (ValueError,KeyError,AssertionError):
                # Full replay has already passed in the group runner.
                pass
        for i,seed,old,new in group:
            variant=owned.replace(old,new,1)
            path=dest/f"mutant_{i}.lsrk"
            answer=None
            if small is not None:
                changed=subset(support+marker+variant,helpers+selected)
                try:
                    answer=run(path,changed)
                except (ValueError,KeyError,AssertionError):
                    pass
            fast=bool(answer and answer["failed"])
            if not fast:
                answer=run(path,support+marker+variant+"\n"+tests)
            assert answer["failed"],seed
            failed=[x["test"] for x in answer["failures"]]
            assert len(failed)==answer["failed"]
            print("refused",i+1,name,failed[0],flush=True)
            results[i]=dict(seed=seed,subject=name,fast=fast,failed=failed,
                            control=list(cases) if fast else "full",
                            command=f"$LASER test {path.name} --json")
    results=[None]*len(seeds)
    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(sweep,groups.items()))
    assert [r["seed"] for r in results]==seeds
    record.write_text(json.dumps(dict(inputs=key,refused=results),indent=2)+"\n")
    report.update(rejected=seeds,seeded_sha256=digest(record.read_bytes()))
    report["commands"].extend(row["command"] for row in results)
