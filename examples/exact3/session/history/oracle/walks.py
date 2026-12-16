"""Keep these extra read-only calls out of the original integration counts."""
import hashlib, json, os, re, shutil
from pathlib import Path
import subprocess


def observe(work,ws,linked):
    arm="linked" if linked else "stock"
    base=work/("observe-"+arm)
    if base.exists(): shutil.rmtree(base)
    (base/"deps").mkdir(parents=True)
    shutil.copyfile("oracle/read_walk.py",base/"exact")
    (base/"exact").chmod(0o755)
    os.link(work.parent/"debug/exact",base/"real")
    log=(work/(arm+"-exact-session.log")).read_text()
    results={}
    for target in ("scroll_clock","scroll_geometry"):
        path=Path(re.search(r"Running tests/"+target+r"\.rs \(([^)]+)\)",log)[1])
        if not path.is_absolute(): path=ws/path
        exe=base/"deps"/target
        os.link(path,exe)
        source=(ws/"session/tests"/(target+".rs")).read_text()
        for name in re.findall(r"^#\[test\]\nfn (\w+)\(",source,re.M):
            hits=base/name
            hits.mkdir()
            output=base/(name+".jsonl")
            env=dict(os.environ,EXACT_SESSION_TEST_PREBUILT="1",HISTORY_CLI=str(base/"real"),
                     HISTORY_TRACE=str(output),HISTORY_HITS=str(hits))
            p=subprocess.run([exe,"--exact",name],cwd=ws/"session",env=env,text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (base/(name+".log")).write_text(p.stdout)
            if p.returncode or "1 passed" not in p.stdout:
                raise RuntimeError(p.stdout[-2000:])
            entry=measure(output,linked)
            entry["target"]=target
            results[name]=entry
            print(arm,name,entry["reads"],entry.get("matches_stock",""),flush=True)
    assert len(results)==12
    (work/(arm+"-walks.json")).write_text(json.dumps(results,indent=2))
    return results


def canonical(data):
    # directories::id hashes the canonical app directory, whose name
    # includes the libtest PID. Preserve session equality and distinctness
    # within each walk. Keep every checkpoint, text and turn field.
    rows=[json.loads(line) for line in data.splitlines()]
    assert rows
    seen={}
    for args,result in rows:
        identity=result["session"]
        assert re.fullmatch("[a-f0-9]{8}",identity)
        result["session"]=seen.setdefault(identity,len(seen))
    return json.dumps(rows,sort_keys=True,ensure_ascii=False).encode()


def measure(output,linked):
    raw=output.read_bytes()
    normalized=canonical(raw)
    observations=raw.splitlines()
    entry=dict(reads=len(observations),sha256=hashlib.sha256(normalized).hexdigest(),
               turns=sum(len(json.loads(line)[1]["turns"]) for line in observations))
    if linked:
        entry["bindings"]=sorted(item.name for item in output.with_suffix("").iterdir())
        expected=output.parents[1]/"observe-stock"/output.name
        entry["matches_stock"]=normalized==canonical(expected.read_bytes())
        assert "ses_record" in entry["bindings"]
    return entry


if __name__=="__main__":
    import run
    observe(run.work,run.ws,run.mode=="linked")
