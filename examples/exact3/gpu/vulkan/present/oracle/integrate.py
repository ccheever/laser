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
    # Keep the original target and driver intact. Include both portable
    # Android tests verbatim in the scratch module for these runs only.
    original=src.read_text()+"\n"+(extra/"android.in").read_text()+"\n"
    original+=Path("oracle/adapter/offscreen.in").read_text()
    src.write_text(original)
    binding=(extra/"abi/unit.rs").read_text()
    def capture(m):
        return m[0]+'''
    if let Some(folder)=std::env::var_os("GV_HITS"){
        let p=std::path::Path::new(&folder).join("'''+m[1]+'''");
        if !p.exists(){std::fs::write(p,b"called").unwrap();}
    }
'''
    def poison(m):
        wrong="0" if m[1]=="gv_present_extent" else "u32::MAX"
        return m[0].replace("Ok(out_ret)",f'''if std::env::var("GV_WRONG").as_deref()==Ok("{m[1]}"){{
        eprintln!("discarded K response {m[1]}");
        return Ok({wrong});
    }}
    Ok(out_ret)''')
    binding=re.sub(r"(?ms)^pub fn (gv_\w+)\([^\n]+\{.*?^}",poison,binding)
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
    adapted=build("overlay",True)
    cases,active=sample(adapted,"overlay")
    assert stock==cases and active==set(entries),(stock,cases,active,entries)
    discarded=[]
    for entry in sorted(entries):
        log=g.run([adapted,"--test-threads=1","--nocapture","--skip","a_closed_diagnostic_pipe"],
                  "wrong-"+entry,(101,-6),{"GV_WRONG":entry})
        log=(g.S/("wrong-"+entry+".log")).read_text()
        assert "discarded K response "+entry in log and "panicked at" in log,entry
        discarded.append(entry)
    src.write_text(overlay(original,True)[0])
    control=build("controls",True)
    refused=[]
    for entry in sorted(entries):
        cases,observed=sample(control,"original-"+entry,{"GV_ORIGINAL":entry})
        assert stock==cases and entry not in observed and observed!=active
        refused.append(entry)
    return dict(stock=stock,adapter_cases=len(stock),entries=entries,wrong_results_detected=discarded,original_body_bypasses_detected=refused)


def suite(g,extra,entries):
    """Use the pristine workspace for the stock and overlay crate suites."""
    tree=extra/"suite"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(g.rust/"gpu",tree,ignore=shutil.ignore_patterns("target",".git"))
    src=tree/"vulkan/src/present.rs"
    args=["cargo","test","--release","--offline","--locked","--manifest-path",
          tree/"Cargo.toml","-p","exact-gpu-vulkan","--features","surface-tests",
          "--","--test-threads=1"]
    def run(name,env):
        log=g.run(args,name,env=env)
        cases=re.findall(r"^test (.*?) \.\.\. ok$",log,re.M)
        passed=sum(map(int,re.findall(r"test result: ok\. (\d+) passed",log)))
        assert cases and passed==len(cases)
        return cases
    stock=run("crate-stock",{})
    body,_=overlay(src.read_text(),False)
    src.write_text(body)
    hits=extra/"crate-hits"
    if hits.exists():
        shutil.rmtree(hits)
    hits.mkdir()
    tests=run("crate-overlay",{"CARGO_ENCODED_RUSTFLAGS":f"--extern=bridge={extra}/liblive.rlib",
                              "GV_HITS":str(hits)})
    # The shipping macOS crate does not select the Android loader tests.
    active={p.name for p in hits.iterdir()}
    assert tests==stock and active==set(entries)-{"gv_present_probe"},active
    return dict(passed_per_side=len(stock),cases=tests,entries=sorted(active))
