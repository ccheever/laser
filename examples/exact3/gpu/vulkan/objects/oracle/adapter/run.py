"""Install forwarding fragments in scratch and compare unmodified suites."""
import audit
import hashlib
import json
import os
import re
import shutil
import subprocess
from pathlib import Path

here = Path(__file__).resolve().parent
s = Path(os.environ["S"])/"integration"
rust = Path(os.environ["RUST_TREE"]).resolve()
s.mkdir(exist_ok=True)
events = []
laser = os.environ["LASER"]


def run(cmd,name,env=None,allowed=(0,)):
    log = s/(name+".log")
    with log.open("w") as f, log.with_suffix(".err").open("w") as err:
        p = subprocess.run(cmd,stdout=f,stderr=err,env={**os.environ,**(env or {})})
    command = " ".join(map(str,cmd)).replace(str(s),"$S/integration").replace(str(rust),"$RUST_TREE").replace(laser,"$LASER")
    command=command.replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    if name=="controls-build":
        command=re.sub(r"(?: -Ldependency=\S+)+"," $CARGO_LINK_PATHS",command)
        command=re.sub(r"=\S+/(lib(?:ash|exact_gpu_device))-\w+.rlib",r"=$CARGO_ARTIFACTS/\1.rlib",command)
    events.append(dict(command=command,exit=p.returncode))
    print("objects",name,p.returncode,flush=True)
    text = log.read_text()+"\n"+log.with_suffix(".err").read_text()
    if p.returncode not in allowed:
        raise RuntimeError(text[-2400:])
    return text


ENTRIES = [
        ("resources","pub(super) type Objects =","storage"),
        ("resources","crate::preflight::minimums(","minimums"),
        ("ffi/transient","pub(crate) fn select_lazily_allocated_type","lazy"),
        ("ffi/resources","pub fn set_layout(","layout"),
        ("ffi/transient","struct LazyMemory","transient"),
        ("ffi/render_pass","pub fn render_pass(","render"),
        ("legacy","fn evict<","evict"),
        ("legacy","#[derive(Default)]\npub(super) struct Cache","live"),
        ("resources","impl Hasher for FxHasher","hash"),
        ("resources","pub fn mip_size","mip"),
        ("resources","fn read(whole: FeedbackFlags","feedback"),
    ]


def install(src):
    for file,marker,name in ENTRIES:
        path = src/(file+".rs")
        body = path.read_text()
        start = body.index(marker)
        if name=="storage":
            end=body.index("macro_rules! resources",start)
            path.write_text(body[:start]+(here/"storage.in").read_text()+"\n"+body[end:])
            continue
        if name=="live":
            begin=body[body.index("    pub fn begin("):body.index("    fn framebuffer(")]
            fragment=(here/"live.in").read_text().replace("    // borrowed begin",begin)
            # Keep the original generic eviction comparison available in
            # the audit. Live owners now go directly through the K cache.
            prefix=body[:start].replace("collections::{BTreeMap, BTreeSet}","collections::BTreeMap")
            helper=body[body.index("fn evict<"):body.index("impl Cache {")]
            path.write_text(prefix+"#[allow(dead_code)]\n"+helper+fragment)
            continue
        if name=="minimums":
            # Keep validation's own staged maps. Lend the same iterator of
            # key/value references for retained K rows at its two readers.
            assert body.count(marker)==2 and body.count("BTreeMap<(u32, u32), u64>")==4
            rows="Vec<((u32, u32), u64)>"
            body=body.replace("BTreeMap<(u32, u32), u64>",rows).replace("crate::preflight::Minimums",rows)
            body=body.replace(marker,"minimums(")
            path.write_text(body+"\n"+(here/"minimums.in").read_text())
            consumer=src/"preflight.rs"
            old=consumer.read_text()
            assert old.count("Option<&Minimums>")==old.count("Some(&p.minimums)")==2
            old=old.replace("Option<&Minimums>", "Option<Box<dyn Iterator<Item=(&(u32,u32),&u64)> + '_>>")
            old=old.replace("(Some(m), _) => Some(m),","(Some(m), _) => Some(Box::new(m.iter())),")
            old=old.replace("Some(&p.minimums)", "Some(Box::new(p.minimums.iter().map(|(k,v)|(k,v))))")
            consumer.write_text(old)
            continue
        end = body.index("\n}",start)+2
        if name=="transient":
            end=body.index("#[cfg(test)]\nmod tests",start)
        elif name!="hash":
            start = body.index("{",start)+1
            if name in ("mip","feedback","layout","render"):
                end = body.index("\n    }",start)
            else:
                end -= 2
        path.write_text(body[:start]+"\n"+(here/(name+".in")).read_text()+body[end:])


def build():
    parts = [Path(x+".lsrk").read_text() for x in ["objects","hash","trim","memory","create","refusal","render_pass","minimums","cache","live","storage"]]
    owner=Path("ownership.lsrk").read_text()
    a=owner.index("fn gv_objects_observe(")
    parts.append(owner[a:owner.index("\n\n",a)])
    imports={}
    for part in parts:
        for module,names in re.findall(r'^from "(.+?)" import (.+)$',part,re.M):
            imports.setdefault(module,set()).update(names.split(", "))
    headers=[f'from "{file}" import '+", ".join(sorted(names)) for file,names in sorted(imports.items())]
    for line in headers:
        dep = line.split('"')[1]
        path = Path("..")/dep if dep=="shared.lsrk" else Path("../shared")/dep
        shutil.copyfile(path,s/dep)
    source = "\n".join(headers+list(re.sub(r"^from .+$","",part,flags=re.M) for part in parts))
    (s/"overlay.lsrk").write_text(source)
    run([laser,"build",s/"overlay.lsrk","--release","--lean","--emit-abi",s/"abi",
         "--static-lib",s/"liboverlay.a"],"overlay-build")
    binding = (s/"abi/overlay.rs").read_text()
    def observe(m):
        return m[0]+'''
    if let Some(path)=std::env::var_os("GV_OBJECTS_TRACE") {
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),
                 "{} {}",std::thread::current().name().unwrap_or("-"),"'''+m[1]+'''").unwrap();
    }
'''
    bridge = re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",observe,binding)
    (s/"bridge.rs").write_text(bridge)
    lib = s/"libgv_objects_bridge.rlib"
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","gv_objects_bridge",
         s/"bridge.rs","-L",s,"-lstatic=overlay","-o",lib],"overlay-bridge")
    return source,lib


def main():
    source,lib=build()
    tree = s/"tree"
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(rust,tree,ignore=shutil.ignore_patterns(".git","target"))
    install(tree/"gpu/vulkan/src")
    controls=audit.audit(s,rust/"gpu/vulkan/src",tree/"gpu/vulkan/src",run,ENTRIES)
    env = dict(RUSTC_WRAPPER=str(here/"wrapper.py"),GV_OBJECTS_DIR=str(s),
               GV_OBJECTS_LIB=str(lib),RUSTDOCFLAGS="-Ldependency="+str(s))
    summary = {}
    for workspace,package in [("gpu","exact-gpu-vulkan"),("game","exact-gpu-census")]:
        args = ["cargo","test","--release","--offline","--locked","--no-fail-fast","-p",package,"--manifest-path"]
        trace = s/(workspace+".trace")
        trace.unlink(missing_ok=True)
        allowed = (0,101) if workspace=="gpu" else (0,)
        a = run([*args,rust/workspace/"Cargo.toml"],workspace+"-stock",allowed=allowed)
        b = run([*args,tree/workspace/"Cargo.toml"],workspace+"-overlay",
                {**env,"GV_OBJECTS_TRACE":str(trace)},allowed=allowed)
        assert events[-1]["exit"]==events[-2]["exit"]
        if events[-1]["exit"]:
            for log in (a,b):
                assert "expected TextureCompressionAstc refusal, got: create Vulkan instance: ERROR_LAYER_NOT_PRESENT" in log
                assert log.count(" ... FAILED")==1
                assert "vulkan_astc_negotiation_and_compressed_zero_init_pass_validation ... FAILED" in log
        def counts(log):
            matches = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",log)
            assert matches
            return [sum(int(row[i]) for row in matches) for i in range(3)]
        def cases(log):
            return sorted(re.findall(r"^test (.*?) \.\.\. (ok|ignored|FAILED)",log,re.M))
        assert cases(a)==cases(b) and counts(a)==counts(b) and counts(b)[0]>0
        calls = sorted(set(trace.read_text().splitlines())) if trace.exists() else []
        if workspace=="gpu": assert any(x.endswith(" gv_objects_lazy") for x in calls)
        summary[package]=dict(passed_per_side=counts(b)[0],failed_per_side=counts(b)[1],ignored_per_side=counts(b)[2],observed=calls)
    if summary["exact-gpu-vulkan"]["failed_per_side"]:
        summary["failure"]="vulkan_astc_negotiation_and_compressed_zero_init_pass_validation failed on both sides with ERROR_LAYER_NOT_PRESENT"
    corpus = run(["cargo","test","--release","--offline","--locked","-p","exact-gpu-vulkan",
                  "--features","corpus","--lib","--manifest-path",rust/"gpu/Cargo.toml"],"corpus",allowed=(0,101))
    if events[-1]["exit"]!=0:
        assert "provide the pinned validator with EXACT_SPIRV_VAL" in corpus
        summary["corpus"] = "build.rs failed at tests/support/bake_corpus.rs:37:32, provide the pinned validator with EXACT_SPIRV_VAL"
    else:
        summary["corpus"] = "stock built, live device traces still required"
    data = json.loads(Path("evidence.json").read_text())
    data["integration"]=dict(commands=events,results=summary,controls=controls,rung3=False,
        source_sha256=hashlib.sha256(source.encode()).hexdigest())
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
    print(summary,flush=True)


if __name__=="__main__":
    main()
