"""Call the installed limits and pipeline wrappers with an inert physical device."""
import json,re
from pathlib import Path

def check(g):
    s=g.S
    adapter=Path("oracle/adapter/limits.in").read_text()+Path("oracle/adapter/scan.in").read_text()
    methods=Path("oracle/adapter/image.in").read_text()+Path("oracle/adapter/select.in").read_text()
    entries=sorted(set(re.findall(r"(?:k|bridge)::(gv_\w+)\(",adapter+methods+Path("oracle/adapter/view.in").read_text()+Path("oracle/adapter/pipeline.in").read_text())))
    code=Path("oracle/extended.in").read_text().split("use limits::*;")[0].replace("../src/","gpu/vulkan/src/")
    host=Path("oracle/host.in").read_text()
    code+=host[host.index("mod trace"):host.index("mod present")]
    source=(g.rust/"gpu/vulkan/src/preflight/limits.rs").read_text()
    code+="use exact_gpu_manifest::vulkan::StageInterface;"+source[source.index("fn f16_artifact"):source.index("    #[test]")]
    # Alter just one result at a time after the library call. A wrapper
    # computing its own answer would hide the alteration.
    code+="mod bridge {"
    for name in entries:
        code+=f'''
        pub fn {name}(q:&mut [u64])->Result<u32,()> {{
            if "{name}"=="gv_admission_select" {{println!("descriptor {{:?}}",q);}}
            if std::env::var("GV_SKIP").as_deref()==Ok("{name}"){{
                eprintln!("skipped {name}");
                return Ok(0)
            }}
            let answer=laser_bridge::{name}(q).unwrap();
            if std::env::var("GV_ALTER").as_deref()==Ok("{name}"){{
                eprintln!("changed {name}");
                return Ok(answer^1)
            }}
            Ok(answer)
        }}'''
    code+="} mod mirror {"+adapter+"}\n"
    driver=Path("oracle/live_pipeline.in").read_text()
    original=(g.rust/"gpu/vulkan/src/preflight/pipelines.rs").read_text()
    code+="mod stock { use crate::limits;"+driver+"mod pipelines {\n"+original+"}}"
    code+="mod active { use crate::mirror as limits;"+driver
    from integrated import pipeline_loans
    code+=pipeline_loans()
    code+="mod pipelines { use super::{Minimums,Preflight};use crate::{convert as cv,*};use ash::vk;impl Preflight<'_> {"+methods+"}}"
    code+=Path("oracle/live.in").read_text()
    (s/"live.rs").write_text(code)
    libs=[json.loads(line) for line in (s/"cargo.log").read_text().splitlines() if line.startswith("{")]
    paths=[Path(p) for x in libs for p in x.get("filenames",[]) if p.endswith(".rlib")]
    args=["rustc","--edition=2024","-O",s/"live.rs","--extern",f"laser_bridge={s}/libbridge.rlib","-o",s/"live"]
    for package in ("exact_gpu_device","exact_gpu_manifest","ash"):
        lib=next(p for p in paths if p.name.startswith("lib"+package+"-"))
        args+=["--extern",f"{package}={lib}"]
    for path in sorted({p.parent for p in paths}): args+=["-L",f"dependency={path}"]
    g.run(args,"live-build")
    out=g.run([s/"live"],"live")
    # Keep the original public messages and the corresponding input
    # loans for the mutation driver, including the first-refusal order.
    words=[json.loads(line[11:]) for line in out.splitlines() if line.startswith("descriptor ")]
    reasons=[line[7:] for line in out.splitlines() if line.startswith("reason ")]
    extra=[]
    assert len(words)>=3 and len(reasons)==3
    for before,reason,code in zip(words[-3:],reasons,[62,65,68]):
        error=reason.encode()
        after=[len(error)]+[0]*39+before[40:]
        for i,b in enumerate(error): after[8+i//8]|=b<<(8*(i%8))
        extra.append(["gv_admission_select",before,after,code])
    assert extra==[json.loads(line) for line in Path("oracle/refusals").read_text().splitlines()]
    for entry in entries:
        g.run([s/"live"],"omit-"+entry,(101,),{"GV_SKIP":entry})
        assert "skipped "+entry in (s/("omit-"+entry+".log")).read_text()
        g.run([s/"live"],"alter-"+entry,(101,),{"GV_ALTER":entry})
        assert "changed "+entry in (s/("alter-"+entry+".log")).read_text()
    assert entries
    return entries
