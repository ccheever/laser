"""Install scratch-only adapters and compare every test name and outcome."""
import json, os, re, shutil
from pathlib import Path
import group as g
from extra import work

def install():
    root=work/"overlay"
    if root.exists():shutil.rmtree(root)
    shutil.copytree(g.rust,root,ignore=shutil.ignore_patterns(".git","target"))
    crate=root/"gpu/vulkan"
    src=crate/"src"
    def adapter(name):return Path("oracle/adapter",name+".in").read_text()
    def replace(name,start,stop,body):
        p=src/(name+".rs")
        s=p.read_text()
        i=s.index(start)
        j=s.index(stop,i) if stop else len(s)
        p.write_text(s[:i]+body+"\n"+s[j:])
    replace("encode","impl Work {","#[cfg(test)]\nmod compressed_zero",adapter("encode"))
    # The private block helper now returns owned bytes for this one write.
    enc=src/"encode.rs"
    enc.write_text(enc.read_text().replace(".as_chunks_mut().0.fill(*block)",".as_chunks_mut::<16>().0.fill(block.as_slice().try_into().unwrap())"))
    replace("render","    vk::Viewport {","/// What a draw reads",adapter("viewport"))
    replace("ffi/borrowed","        if image ==", "fn check_presentation",adapter("submit"))
    replace("ffi/borrowed","fn check_presentation","impl Target {",adapter("borrowed"))
    replace("compute","    lap!(",None,adapter("compute")+adapter("compute_rows"))
    replace("ffi/compute","        // SAFETY:","impl Encoder {",adapter("pipeline"))
    with (src/"ffi.rs").open("a") as out:
        out.write('\n#[allow(dead_code)] pub(crate) mod k { include!(concat!(env!("GV_LIB"),"/runtime.rs")); }\n')
    def mark(m):
        return m[0]+'''
        if let Some(path)=std::env::var_os("GV_CALL_FILE") {
            use std::io::Write;
            writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"'''+m[1]+'''").unwrap();
        }
'''
    code=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",mark,(work/"abi/unit.rs").read_text())
    (work/"runtime.rs").write_text(code)
    manifest=crate/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[package]",'[package]\nbuild = "commands_build.rs"'))
    (crate/"commands_build.rs").write_text((crate/"build.rs").read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("GV_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=unit");'''))
    return root

def integrated():
    root=install()
    data={}
    for workspace,pkg in [("gpu","exact-gpu-vulkan"),("game","exact-gpu-census")]:
        cases=[]
        runs={}
        for label,tree in [("stock",g.rust),("overlay",root)]:
            name=workspace+"-"+label
            trace=work/(name+".calls")
            trace.unlink(missing_ok=True)
            args=["cargo","test","--release","--offline","--locked","--no-fail-fast","-p",pkg,
                  "--manifest-path",tree/workspace/"Cargo.toml"]
            if workspace=="gpu":args.extend(["--features","borrowed-presentation,runtime-creation"])
            if label=="overlay":args.extend(["--config","profile.release.package.exact-gpu-vulkan.codegen-units=17"])
            log=g.run([*args,"--","--test-threads=1"],name,(0,101),env={"GV_LIB":str(work),"GV_CALL_FILE":str(trace)})
            tests=sorted(re.findall(r"^test (.*?) \.\.\. (ok|ignored|FAILED)",log,re.M))
            failures=[n for n,s in tests if s=="FAILED"]
            assert tests and bool(failures)==bool(g.commands[-1]["exit"]), (name,(g.S/(name+".log")).read_text()[-1900:])
            cases.append(tests)
            calls=trace.read_text().splitlines() if trace.exists() else []
            runs[label]=dict(passed=sum(s=="ok" for n,s in tests),ignored=sum(s=="ignored" for n,s in tests),
                             failures=failures,entries=sorted(set(calls)),calls=len(calls))
            print(name,runs[label],flush=True)
        assert cases[0]==cases[1] and not runs["stock"]["entries"]
        if workspace=="gpu":
            assert {"gv_classify","gv_commands_zero","gv_commands_classify","gv_commands_borrowed"}<=set(runs["overlay"]["entries"])
        data[pkg]=runs
    for r in data.values():
        assert set(r["stock"]["failures"]) <= {"vulkan_astc_negotiation_and_compressed_zero_init_pass_validation"}
    if data["exact-gpu-vulkan"]["stock"]["failures"]:
        for label in ["stock","overlay"]:
            assert "ERROR_LAYER_NOT_PRESENT" in (g.S/("gpu-"+label+".log")).read_text()
    data["rung3"]=all(r["overlay"]["entries"] and not r["overlay"]["failures"] for r in data.values())
    (work/"integration.json").write_text(json.dumps(data,indent=2))
    return data

if __name__=="__main__":integrated()
