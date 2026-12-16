"""Install only in scratch. Preserve test source and compare even failing cases."""
import json, os, platform, re, shutil
from pathlib import Path

def pipeline_loans():
    loans=Path("oracle/adapter/pipeline.in").read_text().split("// Recorded frames")[0]
    text=loans.replace("formats.features[&cv::vertex(a.format)].buffer_features.as_raw() as u64",
                        "formats.query(cv::vertex(a.format),vk::ImageUsageFlags::empty()).unwrap()[4]")
    return text+Path("oracle/adapter/view.in").read_text()

def install(g):
    tree=g.S/"integrated"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(g.rust,tree,ignore=shutil.ignore_patterns("target",".git"))
    crate=tree/"gpu/vulkan"
    src=crate/"src"
    limits=src/"preflight/limits.rs"
    original=limits.read_text()
    limits.write_text(Path("oracle/adapter/limits.in").read_text()+Path("oracle/adapter/scan.in").read_text()+"\n"+original[original.index("#[cfg(test)]"):])
    # Four concrete payload declarations in the scratch resource boundary.
    resource=src/"resources.rs"
    old=resource.read_text()
    assert old.count("BTreeMap<(u32, u32), u64>")==4
    resource.write_text(old.replace("BTreeMap<(u32, u32), u64>","crate::preflight::Minimums"))
    pipe=src/"preflight/pipelines.rs"
    original=pipe.read_text()
    pipe.write_text("use super::{Minimums,Preflight}; use crate::{convert as cv,*}; use ash::vk; impl Preflight<'_> {\n"
                    +Path("oracle/adapter/image.in").read_text()+Path("oracle/adapter/select.in").read_text())
    pre=src/"preflight.rs"
    from maps import tables,views
    text=views(tables(pre.read_text()))
    text+=pipeline_loans()
    text=text.replace("*size > self.cx.max_buffer_size","limits::buffer(self.cx,true,*size).is_none()")
    a=text.index("                let size = d\n",text.index("CreateBuffer(h, d)"))
    b=text.index("                    .ok_or(",a)
    text=text[:a]+"                let size=limits::buffer(self.cx,false,d.size)\n"+text[b:]
    start=text.index("        if self",text.index("    fn index_values"))
    end=text.index("            return Err(",start)
    pre.write_text(text[:start]+'''        let mut q=[self.pass.index.map_or(0,|(f,_)|1+f as u64), self.cx.profile.full_draw_index as u64];
        if crate::bridge::gv_admission_index(&mut q).unwrap()!=0 {
'''+text[end:])
    with (src/"lib.rs").open("a") as out:
        out.write('\nuse ffi::bridge;\n')
    with (src/"ffi.rs").open("a") as out:
        out.write('\n#[allow(dead_code)] pub(crate) mod bridge { include!(concat!(env!("GV_LIB"),"/bindings.rs")); }\n')
        out.write('impl Context { pub(crate) fn admission_physical(&self)->u64 { ash::vk::Handle::as_raw(self.physical) } }\n')
    def mark(m):
        return m[0]+'''
        if let Some(path)=std::env::var_os("GV_CALL_FILE") {
            use std::io::Write;
            writeln!(std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap(),"'''+m[1]+'''").unwrap();
        }
'''
    code=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",mark,(g.S/"abi/unit.rs").read_text())
    (g.S/"bindings.rs").write_text(code)
    build=crate/"build.rs"
    # Give the adapter its own build-script target. The two workspace copies
    # share the dependency cache and may otherwise reuse the stock script.
    manifest=crate/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[package]", '[package]\nbuild = "admission_build.rs"'))
    (crate/"admission_build.rs").write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("GV_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=unit");'''))
    return tree

def integrated(g):
    if platform.system()!="Linux":
        return {"rung3":False,"reason":"Linux Vulkan dependent unavailable"}
    tree=install(g)
    results={"rung3":False}
    for ws,pkg in [("gpu","exact-gpu-vulkan"),("game","exact-gpu-census")]:
        runs={}
        names=[]
        for label,folder in [("stock",g.rust),("overlay",tree)]:
            key=ws+"-"+label
            trace=g.S/(key+".calls")
            trace.unlink(missing_ok=True)
            profile=["--config","profile.test.package.exact-gpu-vulkan.codegen-units=17"] if label=="overlay" else []
            out=g.run(["cargo","test",*profile,"--offline","--locked","--no-fail-fast","--manifest-path",
                folder/ws/"Cargo.toml","-p",pkg,"--","--test-threads=1"],key,(0,101),
                env={"GV_LIB":str(g.S),"GV_CALL_FILE":str(trace)})
            tests=re.findall(r"^test (.*?) \.\.\. (ok|ignored|FAILED)",out,re.M)
            assert tests, (key,(g.S/(key+".log")).read_text()[-2400:])
            names.append(sorted(tests))
            failed=[n for n,s in tests if s=="FAILED"]
            assert (g.commands[-1]["exit"]==101)==bool(failed)
            runs[label]=dict(passed=sum(s=="ok" for _,s in tests),ignored=sum(s=="ignored" for _,s in tests),
                             failures=failed,calls=sorted(set(trace.read_text().splitlines())) if trace.exists() else [])
        assert not runs["stock"]["calls"]
        assert sorted(runs["stock"]["failures"])==sorted(runs["overlay"]["failures"]), (pkg,runs)
        assert names[0]==names[1],(set(names[0])^set(names[1]))
        if ws=="gpu":
            assert set(runs["overlay"]["calls"])>={"gv_admission_compute","gv_admission_layout","gv_admission_binding",
                "gv_admission_footprint","gv_admission_scan","gv_admission_transient"}
        results[pkg]=runs
    return results
