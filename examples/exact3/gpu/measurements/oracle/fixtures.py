from pathlib import Path
import os,shutil,json,subprocess,re
from arms import assemble,replay
import metal
def dependencies(ref,work,run):
    gpu=work/"device-workspace"
    shutil.copytree(ref.parent,gpu,dirs_exist_ok=True,ignore=shutil.ignore_patterns("target"))
    src=gpu/"manifest/src"
    with (src/"file.rs").open("a") as f: f.write("\n"+Path("oracle/fields.rs").read_text())
    with (src/"lib.rs").open("a") as f: f.write("\npub use file::{dump_entry,load_entry};\n")
    names=["exact-gpu-device","exact-gpu-manifest","exact-gpu-web-fixture"]
    log=run("cargo","build","--offline","--locked","--manifest-path",gpu/"Cargo.toml","--message-format=json",*[f"-p{p}" for p in names])
    flags=["--edition=2024","-Awarnings"]
    for row in map(json.loads,log.splitlines()):
        if row["reason"]!="compiler-artifact": continue
        name=row["target"]["name"]
        if name.replace("_","-") in names:
            lib=next(Path(f) for f in row["filenames"] if f.endswith(".rlib"))
            flags.extend(["--extern",name+"="+str(lib),"-Ldependency="+str(lib.parent)])
    assert flags.count("--extern")==3
    return gpu,flags
def compile_lib(work,run):
    src=work/"fixture.lsrk"
    src.write_text(assemble("fixture.order"))
    out=work/"fixture"
    if out.exists(): shutil.rmtree(out)
    run(os.environ["LASER"],"build",src,"--release","--lean","--emit-abi",out,"--static-lib",out/"libfixture.a")
    os.environ["GF_ABI"]=str(out/"fixture.rs")
    return ["-Coverflow-checks=yes","--cfg","gm_checked","-Lnative="+str(out),"-lstatic=fixture"]
def reference(ref,work,run):
    gpu,flags=dependencies(ref,work,run)
    src=gpu/"samples.rs"
    shutil.copyfile("oracle/samples.rs",src)
    run("rustc",*flags,src,"-o",work/"samples")
    data=run(work/"samples")
    (work/"samples.lsrk").write_text(data)
    return gpu,flags,data

def install(dest):
    for file in ["gpu","frame_blocks"]:
        shutil.copyfile("oracle/adapter/"+file+".rs",dest/(file+".rs"))
    for file,names in [("canvas","canvas,read"),("quad_recording","quad_frame"),("pipelines","pipelines"),("readback","run"),("quads","check")]:
        (dest/(file+".rs")).write_text('#[path="gpu.rs"] mod gpu;\npub use gpu::{'+names+'};\n')
    for name in ("painter","quads"):
        (dest/name/"manifest.rs").write_text("const PAINTER:bool="+str(name=="painter").lower()+";\n"+Path("oracle/adapter/variant.rs").read_text())

def device(gpu,flags,link,work,run):
    src=gpu/"device_oracle.rs"
    shutil.copyfile("oracle/device.rs",src)
    def trial(which,extra):
        run("rustc",*flags,src,*extra,"-o",work/which)
        return run(work/which)
    clocks=clock_trials(gpu,flags,[],work,run)
    before=trial("device_stock",[])
    install(gpu/"measurements")
    check=clock_trials(gpu,flags,link[3:],work,run)
    assert clocks==check,(clocks,check)
    after=trial("device_k",link)
    assert before==after,(before,after)
    assert before==Path("oracle/device.tsv").read_text()
    run("rustc",*flags,gpu/"samples.rs",*link,"-o",work/"adapted_samples")
    assert run(work/"adapted_samples")==Path("oracle/samples.lsrk").read_text()
    return dict(scripts=len(before.splitlines()),policies=check)

def consumers(gpu,link,run,adapted):
    import sys
    os.environ["CARGO_NET_OFFLINE"]="true"
    results={}
    reason=metal.unavailable()
    for pkg,name in (("metal","bars"),("metal","no_translator"),("painter","memory_and_seeds")):
        if reason and (pkg=="metal" or sys.platform=="darwin"):
            results[name]=metal.skip(name,reason)
            continue
        args=["--offline","--locked","--manifest-path",gpu/"Cargo.toml","-p","exact-gpu-"+pkg,"--test",name]
        if adapted:
            messages=run("cargo","rustc",*args,"--message-format=json","--",*link)
            exe,=[m["executable"] for m in map(json.loads,messages.splitlines()) if m.get("executable") and m["target"]["name"]==name]
            log=run(exe,"--test-threads=1",cwd=gpu/pkg)
        else:
            log=run("cargo","test",*args,"--","--test-threads=1")
        from integration import count
        results[name]=count(log)
    return results

def examples(gpu,link,run,adapted):
    import sys,hashlib
    reason=metal.unavailable()
    if reason:
        return {name:metal.skip(name,reason) for name in ("bake_measurements","matched_metal","matched_wgpu")}
    out=gpu/("baked_k" if adapted else "baked_stock")
    out.mkdir(exist_ok=True)
    results={}
    for pkg,name in [("painter","bake_measurements"),("wgpu","matched_wgpu"),("metal","matched_metal")]:
        extra=["--",*link] if adapted else []
        messages=run("cargo","rustc","--offline","--locked","--manifest-path",gpu/"Cargo.toml",
                     "-p","exact-gpu-"+pkg,"--example",name,"--message-format=json",*extra)
        exe,=[m["executable"] for m in map(json.loads,messages.splitlines()) if m.get("executable") and m["target"]["name"]==name]
        if name=="bake_measurements":
            result=run(exe,out,cwd=gpu/pkg,observe=True)
            (gpu/("bake_"+str(adapted)+".stderr")).write_text(result.stderr)
            if result.returncode:
                lines=result.stderr.splitlines()
                assert "painter fixture registration must match the bake" in lines[2]
                left,right=[line.split("BakedMetalVariant ",1)[1] for line in lines[3:5]]
                assert "kind: Texture," in left and "kind: TextureUnfilterable," in right
                results[name]=dict(exit=result.returncode,error=lines[2],fixture="Texture",bake="TextureUnfilterable")
            else: results[name]=dict(exit=0)
        else:
            run(exe,out,cwd=gpu/pkg)
            results[name]=dict(exit=0)
    results["wire_sha256"]=hashlib.sha256((out/"wgpu.frame").read_bytes()).hexdigest()
    return results

def clock_trials(gpu,flags,link,work,run):
    src=gpu/"clock_trials.rs"
    head=Path("oracle/device.rs").read_text().split("fn run(name:")[0]
    src.write_text(head[:head.index("mod ffi")]+Path("oracle/clock_ffi.rs").read_text()+head[head.index("struct Host"):]+Path("oracle/clock.rs").read_text())
    results={}
    for setting,debug,policy in [("yes","no",["--cfg","gm_checked"]),("no","yes",[])]:
        run("rustc",*flags,"-Cdebug-assertions="+debug,"-Coverflow-checks="+setting,*policy,src,*link,"-o",work/"clock")
        results[setting]=run(work/"clock").splitlines()
        assert results[setting]
    assert results["yes"]!=results["no"]
    return results
