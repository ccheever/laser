"""Run a three-arm allocation experiment in the copied joined tree only."""
from pathlib import Path
import shutil
import subprocess
from random import Random
from statistics import median

def stage(src):
    old="""    let mut dst = vec![0; 256];
    let mut h = vec![0; 64];
    loop {"""
    new="""    let mut bytes = [0; 256];
    let mut words = [0; 64];
    let r = f(p, a, b.as_bytes(), c.as_bytes(), d, &mut words, &mut bytes).unwrap();
    if r != u64::MAX {
        return ((r >> 32) as u32, bytes[..r as u32 as usize].to_vec());
    }
    // Preserve any scratch data written on the refused first attempt.
    let mut dst = Vec::with_capacity(512);
    dst.extend_from_slice(&bytes);
    dst.resize(512, 0);
    let mut h = Vec::with_capacity(128);
    h.extend_from_slice(&words);
    h.resize(128, 0);
    loop {"""
    for name in ("ca","cp"):
        path=src/(name+".rs")
        s=path.read_text()
        assert s.count(old)==1
        path.write_text(s.replace(old,new))

def report(name, raw):
    print(name,"ns / 64 calls. Shipping Rust, joined heap, joined stack")
    print(raw,end="")
    rows=[tuple(map(int,line.split())) for line in raw.splitlines()]
    assert len(rows)==21 and all(len(row)==3 and min(row)>0 for row in rows)
    for a,b in [(1,0),(2,0),(2,1)]:
        ratios=[100*(row[a]/row[b]-1) for row in rows]
        rng=Random(243)
        boot=sorted(median(rng.choices(ratios,k=21)) for _ in range(10000))
        print(f"arm {a} vs {b} {median(ratios):+.2f}% 95% interval [{boot[249]:+.2f}, {boot[9749]:+.2f}]")

def measure(work,bench,lib,external,flags,build,ctx):
    shutil.copy("oracle/meter.rs",work)
    prior=bench/"libadapted_types.rlib"
    extra=["--extern",f"prior_types={prior}"]
    for name,alias,reference in [("checker","adapted_types","contract_types"),
                                 ("producer_bench","contract_types","shipping_types")]:
        entry=work/(name+".rs")
        script=Path("oracle",entry.name).read_text()
        if name=="checker":
            assert script.count("[stock, stock, adapted]")==1
            script=script.replace("[stock, stock, adapted]","[stock, |f| arm!(prior_types, f), adapted]")
        else:
            shutil.copytree(bench/"fixture",work/"prior_fixture")
            for p in (work/"prior_fixture").glob("*.rs"):
                p.write_text(p.read_text().replace("contract_types::","prior_types::"))
            old=script[script.index("fn joined("):script.index("fn main()")]
            new=old.replace("fn joined(","fn prior(").replace("fixture::","prior_fixture::").replace("contract_types::","prior_types::")
            assert script.count("[stock, stock, joined]")==1
            script=script.replace(old,"#[allow(dead_code)]\nmod prior_fixture;\n"+new+old)
            script=script.replace("[stock, stock, joined]","[stock, prior, joined]")
        entry.write_text(script)
        for trace in (False,True):
            build(entry,"-Clto=thin",*(["--cfg","trace"] if trace else []),
                  "--extern",f"{alias}={lib}","--extern",f"{reference}={bench}/stock-archives/libcontract_types.rlib",
                  *extra,*external("contract_syntax","exact_plan"),*flags,"-o",work/name)
            if name=="checker" and not trace:
                cases=ctx.rust/"contract/cli/tests/vnext/llp1223_002.rs"
                results=subprocess.check_output([work/name,cases],text=True).splitlines()
                assert results.count("ok")==2 and results.count("refused")==16
                print("Refinement 2 accepted 16 refused")
            output=subprocess.check_output([work/name],text=True)
            if trace:
                previous=subprocess.check_output([bench/name],text=True).splitlines()
                lines=output.splitlines()
                assert lines[0]==previous[0] and lines[1]==previous[2].replace("arm 2","arm 1")
                print(output,end="")
            else:
                report(name,output)
