import os,shutil,re,sys
import metal
from pathlib import Path
def adapter(ref,dest):
    # Preserve public type definitions, constant declarations, and original test bodies byte for byte.
    a=(ref/"admission.rs").read_text()
    header=a[:a.index("/// A record's rows by process")]
    judged=a[a.index("/// What the judge says"):a.index("/// The median of each side")]
    tests=a[a.index("#[test]"):]
    (dest/"admission.rs").write_text(header+judged+Path("oracle/adapter/admission.rs").read_text()+"\n"+tests)
    shutil.copyfile("oracle/adapter/frame_bar.rs",dest/"frame_bar.rs")
    shutil.copyfile(ref/"frame_bar_tests.rs",dest/"frame_bar_tests.rs")

def count(log):
    passed=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",log)
    assert len(passed)==1 and int(passed[0][0])>0
    names=re.findall(r"^test (.+?) \.\.\. (ok|ignored)\b",log,re.M)
    ok,ignored=map(int,passed[0])
    assert len(names)==ok+ignored and sum(s=="ok" for _,s in names)==ok
    return dict(passed=ok,ignored=ignored,tests=dict(names))

def integrate(ref,work,abi,run):
    gpu=work/"gpu"
    shutil.copytree(ref.parent,gpu,dirs_exist_ok=True,ignore=shutil.ignore_patterns("target"))
    dest=gpu/"measurements"
    os.environ["GM_ABI"]=str(abi/"measure.rs")
    flags=["-Coverflow-checks=yes","--cfg","gm_checked","-Lnative="+str(abi),"-lstatic=measure"]
    results={}
    reason=metal.unavailable() if sys.platform=="darwin" else None
    for who in ("stock","adapter"):
        if who=="adapter": adapter(ref,dest)
        path=work/("tests_"+who)
        run("rustc","--edition=2024","--test",dest/"admission.rs","-o",path,*(flags if who=="adapter" else []))
        results[who]=count(run(path,"--test-threads=1"))
        for name in ("vulkan","metal"):
            if name=="metal" and reason:
                results[who+"_metal"]=metal.skip("exact-gpu-metal admission",reason)
                continue
            pkg="exact-gpu-"+name
            manifest=gpu/"Cargo.toml"
            args=["--offline","--locked","--manifest-path",manifest,"-p",pkg,"--test","admission"]
            os.environ["CARGO_NET_OFFLINE"]="true"
            if who=="stock":
                log=run("cargo","test",*args,"--","--test-threads=1")
            else:
                import json
                messages=run("cargo","rustc",*args,"--message-format=json","--",*flags)
                exe,=[m["executable"] for m in map(json.loads,messages.splitlines()) if m.get("executable") and m["target"]["name"]=="admission"]
                log=run(exe,"--test-threads=1",cwd=gpu/name)
            results[who+"_"+name]=count(log)
    for suffix in ("","_vulkan","_metal"): assert results["stock"+suffix]==results["adapter"+suffix]
    return results

def bypass(ref,work,abi,run):
    # Ensure the original assertions really depend on K's returned classification.
    scratch=work/"bypass"
    scratch.mkdir(exist_ok=True)
    adapter(ref,scratch)
    path=scratch/"admission.rs"
    s=path.read_text()
    assert s.count("for &[index, status, limit]")==1
    path.write_text(s.replace("0[..n]", "0[..0]"))
    os.environ["GM_ABI"]=str(abi/"measure.rs")
    exe=scratch/"tests"
    run("rustc","--edition=2024","--test",path,"-Coverflow-checks=yes","--cfg","gm_checked","-Lnative="+str(abi),"-lstatic=measure","-o",exe)
    log=run(exe,"--test-threads=1",reject=True)
    assert "seeded_readings_over_each_admission_threshold_are_refused ... FAILED" in log
    return int(re.search(r"test result: FAILED\. \d+ passed; (\d+) failed",log)[1])
