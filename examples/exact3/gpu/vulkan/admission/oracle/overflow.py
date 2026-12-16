"""Recompile the arithmetic from the pinned source with independent rustc flags."""
import json,re
from pathlib import Path

def overflow(g):
    rows=[json.loads(line) for line in Path("oracle/expanded").read_text().splitlines()]
    source=(g.rust/"gpu/manifest/src/vulkan/mod.rs").read_text()
    expr=re.search(r"map_or\(0, \|v\| (\(v.location .*?)\);",source)[1]
    image=(g.rust/"gpu/vulkan/src/preflight/pipelines.rs").read_text()
    product=re.search(r"checked_mul\((u64::from\(d.format.block_rows\(h\)\) .*?)\)",image)[1]
    adapter=Path("oracle/adapter/limits.in").read_text()
    signal=adapter[adapter.index("fn overflow("):adapter.index("pub(crate) struct Formats")]
    code=signal+'''
#[path="abi/unit.rs"] mod bridge;
use std::{hint::black_box,panic::{catch_unwind,AssertUnwindSafe}};
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut cases=0;
    let mut panics=0;
    let mut compare=|raw:&[u64],warning:u32,flag:usize,call:fn(&mut [u64])->Result<u32,_>,stock:&dyn Fn()| {
        let mut q=raw.to_vec();
        let mut expected=q.clone();
        let code=call(&mut expected).unwrap();
        q[flag]+=if flag==33 {2}else{1};
        let before=q.clone();
        let notify=call(&mut q).unwrap();
        assert_eq!(notify,warning);
        assert_eq!(q,before);
        let reference=catch_unwind(AssertUnwindSafe(stock)).is_err();
        let failed=catch_unwind(||overflow(notify)).is_err();
        assert_eq!(reference,failed);
        if !failed {
            q[flag]=raw[flag];
            assert_eq!(code,call(&mut q).unwrap());
            assert_eq!(expected,q);
        }
        cases+=1;
        panics+=i32::from(failed);
    };
'''
    for n,q,after,result in rows:
        if n=="gv_admission_select" and 1073741823 in q and result==0:
            for loc in [0x3fffffff,0x40000000,0x40000001,0xffffffff]:
                v=[loc if x==1073741823 else x for x in q]
                op=expr.replace("v.location",f"black_box({loc}u32)")
                code+=f'compare(&{v},{256 if loc==0xffffffff else 257},6,bridge::{n},&||{{black_box({op});}});\n'
        if n=="gv_admission_image" and q[2]==1<<31 and q[5]==1<<31:
            op=product.replace("u64::from(d.format.block_rows(h))","black_box(1u64<<31)").replace("layers","black_box(1u64<<33)")
            code+=f'compare(&{q+[0]},257,16,bridge::{n},&||{{black_box({op});}});\n'
    code+='''
    let mut counts=[0;36];
    counts[13]=u32::MAX as u64;
    compare(&counts,256,33,bridge::gv_admission_counts,&||{let mut n=black_box(u32::MAX);n+=1;black_box(n);});
    counts[13]=0;
    counts[33]=1;
    counts[18]=u32::MAX as u64;
    counts[19]=1;
    counts[3]=u32::MAX as u64;
    counts[4]=1;
    compare(&counts[..34],256,33,bridge::gv_admission_counts,&||{black_box(black_box([u32::MAX,1]).iter().sum::<u32>());});
    println!("{cases} {panics}");
}
'''
    # Name the error type directly from the generated binding.
    sig=re.search(r"pub fn gv_admission_select.*?-> (.*?) \{",(g.S/"abi/unit.rs").read_text())[1]
    code=code.replace("Result<u32,_>",sig).replace("use std::{hint", "use bridge::*; use std::{hint")
    path=g.S/"overflow.rs"
    path.write_text(code)
    results=[]
    for checks,debug in [("yes","no"),("no","yes")]:
        exe=g.S/"overflow"
        key="overflow-"+checks
        g.run(["rustc","--edition=2024","-O","-C","overflow-checks="+checks,"-C","debug-assertions="+debug,
               path,"-L",f"native={g.S}","-lstatic=unit","-o",exe],key+"-build")
        cases,panics=map(int,g.run([exe],key).split())
        assert cases>0 and panics==(cases if checks=="yes" else 0)
        results.append(dict(checks=checks,debug=debug,cases=cases,panics=panics))
    return results
