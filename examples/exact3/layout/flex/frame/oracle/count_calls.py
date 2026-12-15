"""Profile crossings in a fresh, untimed copy of the integrated edge example."""
import json,re
from workspace import OUT,run
from check import library,install
from adapter.integrate import prepare

def profile():
    abi=OUT/"framecounts"
    library(abi.name)
    path=abi/"flex.rs"
    names=[]
    def hook(match):
        name=match[1]
        index=len(names)
        names.append(name)
        text=f"\n    crate::CALLS[{index}].fetch_add(1,std::sync::atomic::Ordering::Relaxed);"
        if name=="fx_f_run":
            text+='\n    crate::OPS[op as usize].fetch_add(1,std::sync::atomic::Ordering::Relaxed);'
        return match[0]+text
    body=re.sub(r"^pub fn (fx_\w+)\(.*?-> Result<.*?, LaserError> \{",hook,path.read_text(),flags=re.M)
    assert "fx_f_run" in names
    body+="""
use std::sync::atomic::AtomicUsize;
pub static CALLS:[AtomicUsize;N]=[const {AtomicUsize::new(0)};N];
pub static OPS:[AtomicUsize;10]=[const {AtomicUsize::new(0)};10];
"""+f"const N:usize={len(names)};\n"
    path.write_text(body)
    work,env=prepare("geoframecounts",abi.name)
    src=work/"layout/flex/src"
    install(src,True)
    example=src.parent/"examples/share_edges.rs"
    body=example.read_text().rstrip()
    assert body.endswith("}")
    example.write_text(body[:-1]+"""
    for n in flex_k::CALLS.iter().chain(&flex_k::OPS){
        println!("{}",n.load(std::sync::atomic::Ordering::Relaxed));
    }
}
""")
    env["CARGO_TARGET_DIR"]=str(OUT/"target-geoframecounts")
    result=run("cargo","build","--offline","--locked","--release","--jobs","1","-p","exact-layout-flex",
               "--example","share_edges","--message-format=json",cwd=work,env=env,log="frame-counts-build.log")
    records=[json.loads(x) for x in result.stdout.splitlines() if x.startswith("{")]
    [exe]=[r["executable"] for r in records if r.get("executable")]
    values=list(map(int,run(exe).stdout.split()))
    assert len(values)==len(names)+10 and sum(values[-10:])==values[names.index("fx_f_run")]
    labels=names+[f"fx_f_run[{i}]" for i in range(10)]
    calls=sorted(zip(labels,values),key=lambda pair:-pair[1])
    data="function,calls\n"+"".join(f"{name},{n}\n" for name,n in calls if n)
    (OUT/"frame-counts.csv").write_text(data)
    print(sum(values[:-10]),"crossings")
    print(data)

if __name__=="__main__":profile()
