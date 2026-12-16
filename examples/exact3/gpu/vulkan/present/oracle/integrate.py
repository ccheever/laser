"""Run the pin's portable sample unchanged against the K archive."""
import json
from pathlib import Path
import re
import shutil
from adapter.overlay import overlay

def check(g,extra):
    ws=g.S/"gpu"
    crate=ws/"vulkan"
    pin=g.rust/"gpu/vulkan"
    for path in ("tests/presentation/driver.rs","src/present.rs","src/timing.rs"):
        shutil.copyfile(pin/path,crate/path)
    assert (pin/"tests/presentation.rs").read_bytes()==(crate/"tests/presentation.rs").read_bytes()
    src=crate/"src/present.rs"
    original=src.read_text()
    binding=(extra/"abi/unit.rs").read_text()
    def capture(m):
        return m[0]+'''
    if let Some(folder)=std::env::var_os("GV_HITS"){
        let p=std::path::Path::new(&folder).join("'''+m[1]+'''");
        if !p.exists(){std::fs::write(p,b"called").unwrap();}
    }
'''
    (extra/"live.rs").write_text(re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",capture,binding))
    g.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge","-O",
           extra/"live.rs","-L",f"native={extra}","-lstatic=policy","-o",extra/"liblive.rlib"],"live-bridge")
    cmd=["cargo","rustc","--release","--offline","--locked","--manifest-path",ws/"Cargo.toml",
         "-p","exact-gpu-vulkan","--test","presentation","--features","surface-tests","--message-format=json"]
    def build(name,link):
        args=[*cmd,"--","--extern",f"bridge={extra}/liblive.rlib"] if link else cmd
        output=g.run(args,"build-"+name)
        return next(a["executable"] for a in map(json.loads,output.splitlines())
                    if a.get("executable") and a["target"]["name"]=="presentation")
    hits=extra/"hits"
    def sample(binary,name,env=None):
        if hits.exists():shutil.rmtree(hits)
        hits.mkdir()
        log=g.run([binary,"--test-threads=1"],name,env={"GV_HITS":str(hits),**(env or {})})
        cases=re.findall(r"^test (.*?) \.\.\. ok$",log,re.M)
        assert cases and "0 failed" in log
        return cases,{p.name for p in hits.iterdir()}
    stock,empty=sample(build("stock",False),"stock")
    assert not empty
    body,entries=overlay(original,False)
    src.write_text(body)
    cases,active=sample(build("overlay",True),"overlay")
    assert stock==cases and active==set(entries),(stock,cases,active,entries)
    src.write_text(overlay(original,True)[0])
    control=build("controls",True)
    refused=[]
    for entry in sorted(entries):
        cases,observed=sample(control,"original-"+entry,{"GV_ORIGINAL":entry})
        assert stock==cases and entry not in observed and observed!=active
        refused.append(entry)
    return dict(stock=stock,adapter_cases=len(stock),entries=entries,original_body_bypasses_detected=refused)
