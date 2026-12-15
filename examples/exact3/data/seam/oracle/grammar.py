"""Run the generated public API comparison in both release builds."""
import json, os
from pathlib import Path

def compare(d,run,rust):
    rust("grammar")
    out=run("cargo","build","--target-dir",os.environ["CARGO_TARGET_DIR"],
            "--manifest-path",d/"integrated/Cargo.toml","--release","--offline","--locked",
            "--message-format=json","-p","exact-data-seam")
    libs={j["target"]["name"]:f for j in map(json.loads,out.splitlines())
          for f in j.get("filenames",[]) if f.endswith((".rlib",".dylib",".so"))}
    args=["rustc","--edition=2021","-O","-Clto=thin","-Ccodegen-units=1","-Cpanic=abort","-L",d]
    for directory in sorted({str(Path(f).parent) for f in libs.values()}):
        args.extend(["-L","dependency="+directory])
    for name in ("exact_data_seam","serde_json"):
        args.extend(["--extern",name+"="+libs[name]])
    run(*args,"oracle/grammar.rs","-o",d/"overlay-grammar")
    def collect(*args):
        return [run(d/exe,*args).splitlines() for exe in ("grammar","overlay-grammar")]
    stock,overlay=collect()
    assert len(stock)==len(overlay)==1000
    if stock!=overlay:
        block=next(i for i,(a,b) in enumerate(zip(stock,overlay)) if a!=b)
        left,right=collect(block)
        for a,b in zip(left,right):
            if a!=b:
                raise SystemExit(f"Stock {a}\nOverlay {b}")
        raise SystemExit(f"Block {block} differed but replay matched")
    return len(stock)*1000
