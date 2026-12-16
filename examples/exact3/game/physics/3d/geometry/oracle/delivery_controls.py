"""Poison outputs after K returns, using a separate copy of the real query client."""
import json,os,re,subprocess
from pathlib import Path
from check import build,run

def controls():
    game=build/"integrated/game"
    geo=game/"physics/3d/src/geometry"
    # Keep the production Cargo run free of fault hooks. Rebuild the
    # existing test binary after introducing the per-entry control.
    query=geo/"query_shapes.rs"
    module=geo/"mod.rs"
    original={p:p.read_text() for p in (query,module)}
    flags=f"-Ldependency={build} --extern group_bridge={build}/libgroup_bridge.rlib"
    env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags,CARGO_PROFILE_DEV_DEBUG="0")
    # Take the entries from the assembled adapter. The Frame methods
    # have their own controls in the private observer.
    entries=re.findall(r"\bfn (\w+)\(",original[query].split("#[cfg(all(test, debug_assertions))]")[0])
    frame={"new","point","kp","place","reach"}
    assert frame.issubset(entries)
    active=["read"]+[name for name in entries if name not in frame]
    faults={
        "read":(module,"let request=kg::p3_geo_read","let request=0;"),
        "cast_shape":(query,"valid(kg::p3_cast_shape",'return Err(StepError::Invalid("convex query shape"));'),
        "query_leaves":(query,"index.tree.query(bounds,visit)","return;"),
        "next_packet":(query,"let packet=kg::p3_geo_packet","return Ok(None);"),
        "query_checked":(query,"let part=self.next_packet",'return Err(StepError::Invalid("query shape bounds"));'),
        "query_parts":(query,"while let Some((next,part))=","return;"),
    }
    assert set(active)==set(faults) and len(active)==len(faults),active
    try:
        for key in active:
            path,marker,change=faults[key]
            text=path.read_text()
            assert text.count(marker)==1
            begin=text.index(marker)
            at=begin if key=="query_leaves" else text.index("{" if key=="query_parts" else ";",begin)+1
            test='std::env::var("P3_DELIVERY").as_deref()==Ok("'+key+'")'
            if key=="read":
                hook="let request=if "+test+"{0}else{request};"
            else:
                hook="if "+test+"{"+change+"}"
            path.write_text(text[:at]+hook+text[at:])
        cmd=["cargo","test","--offline","--locked","-p","exact-game-physics-3d","--test","queries","--no-run","--message-format=json"]
        proc=subprocess.run(cmd,env=env,cwd=game,capture_output=True,text=True)
        if proc.returncode:
            print(proc.stdout[-1800:],proc.stderr[-500:])
            proc.check_returncode()
        [exe]=[row["executable"] for row in map(json.loads,proc.stdout.splitlines())
               if row.get("executable") and row["target"]["name"]=="queries"]
        result={}
        for key in ["clean",*active]:
            log=run("env","P3_DELIVERY="+key,exe,"--include-ignored","--test-threads=1",reject=key!="clean")
            failed=re.findall(r"^test (.+) \.\.\. FAILED$",log,re.M)
            passed=re.findall(r"^test (.+) \.\.\. ok$",log,re.M)
            assert len(passed)+len(failed)==4 and bool(failed)==(key!="clean"),(key,log[-1000:])
            result[key]=dict(passed=len(passed),failed=failed)
            print("delivery",key,len(failed),"failed",flush=True)
        return dict(command=cmd,entries=active,tests=result)
    finally:
        for p,source in original.items(): p.write_text(source)
