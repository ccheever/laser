"""Call the installed limit wrappers with an inert physical device."""
import json,re
from pathlib import Path

def check(g):
    s=g.S
    adapter=Path("oracle/adapter/limits.in").read_text()+Path("oracle/adapter/scan.in").read_text()
    entries=sorted(set(re.findall(r"(?:k|bridge)::(gv_\w+)\(",adapter)))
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
            let answer=laser_bridge::{name}(q).unwrap();
            if std::env::var("GV_ALTER").as_deref()==Ok("{name}"){{
                eprintln!("changed {name}");
                return Ok(answer^1)
            }}
            Ok(answer)
        }}'''
    code+="} mod mirror {"+adapter+"}\n"+Path("oracle/live.in").read_text()
    (s/"live.rs").write_text(code)
    libs=[json.loads(line) for line in (s/"cargo.log").read_text().splitlines() if line.startswith("{")]
    paths=[Path(p) for x in libs for p in x.get("filenames",[]) if p.endswith(".rlib")]
    args=["rustc","--edition=2024","-O",s/"live.rs","--extern",f"laser_bridge={s}/libbridge.rlib","-o",s/"live"]
    for package in ("exact_gpu_device","exact_gpu_manifest","ash"):
        lib=next(p for p in paths if p.name.startswith("lib"+package+"-"))
        args+=["--extern",f"{package}={lib}"]
    for path in sorted({p.parent for p in paths}): args+=["-L",f"dependency={path}"]
    g.run(args,"live-build")
    g.run([s/"live"],"live")
    for entry in entries:
        g.run([s/"live"],"alter-"+entry,(101,),{"GV_ALTER":entry})
        assert "changed "+entry in (s/("alter-"+entry+".log")).read_text()
    assert entries
    return entries
