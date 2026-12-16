"""Run both public APIs in the same process, using the stock Cargo package."""
import os, shutil, re
from pathlib import Path
from integrate import overlay

def differential(rust,work,run):
    dest=work/'stock/plan/kernel-helpers/examples/generated'
    dest.mkdir(exist_ok=True)
    for f in (overlay(rust,work)/'plan/kernel-helpers/src').glob('*.rs'):
        if f.stem!='lib':
            shutil.copyfile(f,dest/f.name)
        else:
            body=f.read_text().replace('concat!(env!("OUT_DIR"), "/kh.rs")','env!("KH_ABI")')
            (dest/'main.rs').write_text(body+'\nmod cases; mod scaling; fn main(){ cases::run(); scaling::run(); }\n')
    shutil.copyfile('oracle/generated/cases.rs',dest/'cases.rs')
    shutil.copyfile('oracle/generated/scaling.rs',dest/'scaling.rs')
    os.environ['KH_ABI']=str(work/'abi/kh.rs')
    run('cargo','rustc','--offline','--locked','--release','-p','exact-plan-kernel-helpers',
        '--example','generated','--','-L',str(work),cwd=work/'stock')
    result=run(str(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/generated"))
    print(result,flush=True)
    counts={k:int(n) for k,n in re.findall(r'^(\w+) (\d+)$',result,re.M)}
    scaling=re.findall(r'^scale (\w+) n=(\d+) rust_ns=(\d+) k_ns=(\d+)$',result,re.M)
    assert len(scaling)==24,scaling
    assert counts and all(n>=1_000_000 for n in counts.values())
    counts['scaling']=[dict(entry=e,n=int(n),rust_ns=int(r),k_ns=int(k)) for e,n,r,k in scaling]
    return counts

if __name__=='__main__':
    from check import rust,work,run
    differential(rust,work,run)
