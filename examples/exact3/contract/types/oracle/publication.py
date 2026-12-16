"""Replay real checker and expansion outputs into the published K directory."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess

def check(ctx,tree):
    import combined
    stage=ctx.step("publication")
    root=ctx.root/"oracle/producer"
    stage["inputs"]={p.name:ctx.sha(p) for p in sorted(root.iterdir()) if p.is_file()}
    # Give the producer its own audited copy of the generated bindings.
    # This leaves the joined library and its original tests unchanged.
    raw=(ctx.work/"combined/ct.rs").read_text()
    used=set()
    for src in root.glob("*.rs"):
        used.update(re.findall(r"\bk::(ct_\w+)\(",src.read_text()))
    seen=set()
    def guard(m):
        name=m[1]
        if name not in used:return m[0]
        seen.add(name)
        return m[0]+f'\nif std::env::var("CT_SKIP_PRODUCER").as_deref()==Ok("{name}") {{return Ok(Default::default());}}\n'
    raw=re.sub(r"(?m)^pub fn (ct_\w+)\(.*\) -> Result<\w+, LaserError> \{",guard,raw)
    assert used==seen and len(used)>=4,(used,seen)
    source=ctx.work/"publication.rs"
    source.write_text(raw+"".join(f'\npub mod {m} {{ pub use crate::ffi; }}\n' for m in ["frame","frames",*ctx.EXTRA]))
    lib=ctx.work/"libproducer_ffi.rlib"
    ctx.run("rustc","--edition=2021","--crate-name","producer_ffi","--crate-type=rlib","-O",source,
            "-Lnative="+str(ctx.work),"-lstatic=joined","-o",lib,cwd=ctx.rust)
    args=[a for x in ctx.REFERENCE[1:] for a in ("--extern",ctx.external(x.replace("-","_")))]
    # Compile the fixture inside each real crate. The same check_all and
    # infer calls reach the shipping checker and then the installed graph.
    expected=(root/"expected.tsv").read_text()
    for name,src in [("stock",ctx.src),("joined",tree/"contract/types/src")]:
        folder=ctx.work/("publication-"+name)
        shutil.copytree(src,folder)
        (folder/"producer").mkdir()
        for p in root.glob("*.rs"):
            target=folder/"producer"/("mod.rs" if p.name=="main.rs" else p.name)
            target.write_text(p.read_text().replace("use contract_types::","use crate::").replace("fn main()","pub fn main()"))
        with (folder/"lib.rs").open("a") as f:f.write("\nmod producer;\nfn main(){producer::main();}\n")
        links=combined.extern(lib) if name=="joined" else ["--extern",f"ct_ffi={lib}"]
        binary=ctx.work/(name+"_publication")
        ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",folder/"lib.rs",
                *ctx.dependencies(),*args,*links,"-o",binary,cwd=ctx.rust)
        observed=ctx.run(binary)
        (ctx.work/(name+"-publication.tsv")).write_text(observed)
        assert observed==expected,(name,observed[-350:],expected[-350:])
        stage[name]=hashlib.sha256(observed.encode()).hexdigest()
    stage["rejected"]=[]
    for export in sorted(used):
        proc=subprocess.run([binary],cwd=ctx.work,env=dict(os.environ,CT_SKIP_PRODUCER=export),
                            capture_output=True,text=True,timeout=15)
        assert proc.returncode or proc.stdout!=expected,export
        stage["rejected"].append(export)
    stage["totals"]=expected.splitlines()[-1]
    print("Published",stage["totals"],"skips",stage["rejected"])

def bench(ctx,lib,link):
    # Use the same producer with the installed checker. The Rust arm
    # observes the shipping API without creating a second lease.
    folder=ctx.work/"fixture"
    folder.mkdir()
    for p in (ctx.root/"oracle/producer").glob("*.rs"):
        code=p.read_text()
        if p.name=="main.rs":
            code=code.replace("mod bridge;","pub mod bridge;").replace("fn pure(","pub fn pure(")
        (folder/("mod.rs" if p.name=="main.rs" else p.name)).write_text(code)
    for src in ("meter.rs","producer_bench.rs"):
        shutil.copy(ctx.root/"oracle"/src,ctx.work)
    for trace in (False,True):
        ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",ctx.work/"producer_bench.rs",
                *ctx.dependencies(),"-Ldependency="+str(ctx.work),
                "--extern",ctx.external("contract_types").replace("contract_types=","shipping_types="),
                "--extern",f"contract_types={lib}","--extern",ctx.external("exact_plan"),
                "--extern",ctx.external("contract_syntax"),*link,*(["--cfg","trace"] if trace else []),
                "-o",ctx.work/"producer_bench",cwd=ctx.rust)
        out=ctx.run("./producer_bench")
        if trace:print(out,end="")
        else:ctx.summarize("joined-checker-publication",out,64)
