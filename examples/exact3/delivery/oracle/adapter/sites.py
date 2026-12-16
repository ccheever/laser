"""Intervene on one compiled call at a time, including repeated uses of one symbol."""
from pathlib import Path
import csv, collections, hashlib, json, os, re, subprocess

here=Path(__file__).parent

def inventory(dst):
    # The same overlay generator serves the stock comparisons, challenge
    # binaries and signed journeys. Include cfg-gated and error-only paths.
    rows={}
    files=list((dst/"delivery/src").glob("*.rs"))+[dst/"trust/src/lib.rs"]
    for path in sorted(files):
        if path.name.endswith("_tests.rs"): continue
        body=path.read_text()
        functions=list(re.finditer(r"(?m)^[ \t]*(?:pub(?:\(\w+\))? +)?(?:const +)?fn +(\w+)\b",body))
        for i,fn in enumerate(functions):
            end=functions[i+1].start() if i+1<len(functions) else len(body)
            code=body[fn.start():end]
            caller=path.relative_to(dst).as_posix()+"/"+fn[1]
            # Additional review guard for paths the current host cannot run.
            # Re-audit changes to consumers even if symbols stayed the same.
            shape=hashlib.sha256(code.encode()).hexdigest()
            for m in re.finditer(r"::((?:del_|trust_|base_)\w+)\s*\(",code):
                line=body.count("\n",0,fn.start()+m.start())+1
                key=f"{path.name}:{line}:{m[1]}"
                assert key not in rows,key
                rows[key]=(caller,shape)
    assert rows
    return rows

def contracts():
    with (here/"consumers.tsv").open() as f:
        rows=list(csv.DictReader(f,delimiter="\t"))
    by_site={r["site"]:r for r in rows}
    assert rows and len(by_site)==len(rows)
    return by_site


def binaries(run,dst,env,extra=False):
    data=run("cargo","test","--offline","--locked","-p","exact-delivery",*(["--lib","--test","audit_sites"] if extra else ["-p","exact-apple-delivery"]),
             "--no-run","--message-format=json",env=env,cwd=dst)
    result={}
    for msg in map(json.loads,data.splitlines()):
        exe=msg.get("executable")
        if not exe or not msg["profile"]["test"]: continue
        cwd=Path(msg["manifest_path"]).parent
        for line in run(exe,"--list",cwd=cwd,env=env).splitlines():
            if line.endswith(": test"):
                name=line[:-6]
                if name in result: raise AssertionError(name)
                result[name]=(exe,cwd)
    return result

def witnesses(work):
    samples=collections.defaultdict(list)
    for f in (work/"sites").iterdir():
        keys=set(f.read_text().splitlines())
        for key in keys:
            samples[key].append((len(keys),f.name))
    return samples

def trial(work,env,bins,name,key,mode):
    exe,cwd=bins[name]
    marker=work/"trial-mark"
    marker.unlink(missing_ok=True)
    record=work/"trial-record"
    bypass=work/"trial-bypass"
    bypass.unlink(missing_ok=True)
    if mode==5: record.unlink(missing_ok=True)
    env=dict(env,DELIVERY_TRIAL=f"{key}/{mode}",DELIVERY_MARK=str(marker),
             DELIVERY_RECORD=str(record),DELIVERY_BYPASS=str(bypass))
    for k in ("DELIVERY_HITS","DELIVERY_SITES"): env.pop(k,None)
    # Reuse the already linked executable. No filtered Cargo rebuilds.
    try:
        p=subprocess.run([exe,"--exact",name,"--test-threads=1"],env=env,cwd=cwd,
                         text=True,capture_output=True,timeout=12)
    except subprocess.TimeoutExpired:
        return "timeout"
    if not marker.exists() or marker.read_text()!=key:
        if mode==4 and bypass.exists() and not marker.exists():
            if p.returncode==0 and "1 passed;" in p.stdout: return "miss-pass"
            if p.returncode==101 and "1 failed;" in p.stdout: return "miss-failed"
        return "miss"
    if p.returncode==0 and "1 passed;" in p.stdout: return "pass"
    if p.returncode==101 and "1 failed;" in p.stdout: return "failed"
    return "other"

def challenge_sites(work,env,bins,rows):
    required=contracts()
    samples=witnesses(work)
    # A missing production site cannot be covered up by a unit probe or
    # another use of the same symbol. Compare before considering replies.
    assert samples.keys()==rows.keys(),("unobserved sites",sorted(rows.keys()-samples.keys()),
        "unknown sites",sorted(samples.keys()-rows.keys()))
    assert rows.keys()==required.keys(),("changed sites",sorted(required.keys()-rows.keys()),
                                        sorted(rows.keys()-required.keys()))
    evidence={}
    bypasses={}
    for key,(caller,digest) in sorted(rows.items()):
        spec=required[key]
        assert caller==spec["caller"],(key,caller)
        ordinary={name for _,name in samples[key] if "audit_reply_" not in name}
        assert ordinary or spec["ordinary"]=="0",("missing ordinary call",key)
        name=spec["case"]
        mode=int(spec["mode"])
        assert mode in (1,2,3) and name in bins,(key,name)
        # Re-run exactly one named test in two fresh processes. The marker
        # records the real binding site after K has returned in both arms.
        for change,want in [(5,"pass"),(mode,"failed")]:
            result=trial(work,env,bins,name,key,change)
            assert result==want,("adapter reply",key,name,change,result,want)
        evidence[key]=[name,mode]
        # Replace this site alone with a Rust replay of the captured
        # reply and all edited slices. Even a passing test must lose
        # the live marker required above. A timeout is never a refusal.
        skipped=trial(work,env,bins,name,key,4)
        assert skipped in ("miss-pass","miss-failed"),("bypass",key,name,skipped)
        bypasses[key]=skipped
    # Supplement the runtime tests with a review boundary for new branches
    # inside consumers. This runs last, so a textual change cannot earn
    # credit for rejecting a live fault in the behavioral comparison.
    changed=[key for key,(_,digest) in rows.items() if required[key]["consumer_sha256"]!=digest]
    assert not changed,("review changed adapter consumers",changed)
    print("sites",len(rows),"observed",len(samples),"challenged",len(evidence),flush=True)
    (work/"interventions.json").write_text(json.dumps(evidence,indent=2))
    assert bypasses.keys()==required.keys()
    print("Rust substitutions refused",len(bypasses),dict(collections.Counter(bypasses.values())),flush=True)
    return evidence,bypasses
