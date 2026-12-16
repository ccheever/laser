"""Exercise the installed loader body before the expensive Cargo suites."""
import re
from pathlib import Path

def compare(d, reference, run):
    adapter=Path("oracle/adapter")
    body=(adapter/"entries.rs").read_text().split("// regions/loader.rs loader_from\n",1)[1].split("\n// ",1)[0]
    signature=reference.split("{",1)[0]
    source=(d/"abi/regions.rs").read_text()
    for index,name in enumerate(["loader_from","loader_error"],1):
        source,count=re.subn(r"^pub fn web_regions_"+name+r"\([^\n]+\) -> Result<[^\n]+> \{",
            lambda m:m[0]+"\n    if super::super::SKIP.load(std::sync::atomic::Ordering::Relaxed)=="+str(index)+" {return Ok(0);}",source,flags=re.M)
        assert count==1,name
    # Seed B preserves both real calls. A binding inventory check and
    # a normal differential cannot tell this function from the adapter.
    seed=signature.replace("fn loader_from(","fn discarded(")+"""{
    let mut dst=[0;512];
    let _=regions_k::web_regions_loader_from(source.as_bytes(),kernel.as_bytes(),data.as_bytes(),
        hints.as_bytes(),source_row.unwrap_or_default().as_bytes(),source_row.is_some(),redirects,&mut dst,&mut [0]);
    let _=regions_k::web_regions_loader_error(1,&mut dst);
    """+reference.split("{",1)[1]
    program="mod regions_k {\n"+source+"\n}\n"+(adapter/"bridge.rs").read_text().split("fn wire(")[0]
    program+=(adapter/"pages.rs").read_text()+reference.replace("fn loader_from(","fn stock(")
    program+=signature+"{\n"+body+"\n}\n"+seed
    program+=r'''
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
static SKIP:AtomicUsize=AtomicUsize::new(0);
fn decode(s:&str)->String {
    let v=(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect();
    String::from_utf8(v).unwrap()
}
fn main(){
    let mut changes=[0;4];
    let mut total=0;
    for line in include_str!("vectors.tsv").lines(){
        let f=line.split('\t').collect::<Vec<_>>();
        let src=decode(f[1]);
        let kernel=if f[0]=="overlap" {"K"} else {"/kernel.js"};
        let (data,hints,row)=(decode(f[2]),decode(f[3]),decode(f[4]));
        let present=(f[5]=="true").then_some(row.as_str());
        let redirects=f[6]=="true";
        for prefix in [0,REGION_PAGE-4] {
            let s="a".repeat(prefix)+&src;
            let expected=stock(&s,kernel,&data,&hints,present,redirects);
            SKIP.store(0,Relaxed);
            assert_eq!(loader_from(&s,kernel,&data,&hints,present,redirects),expected);
            assert_eq!(discarded(&s,kernel,&data,&hints,present,redirects),expected);
            total+=1;
            if prefix!=0 {continue;}
            for i in 1..=2{
                SKIP.store(i,Relaxed);
                changes[i-1]+=usize::from(loader_from(&s,kernel,&data,&hints,present,redirects)!=expected);
                changes[i+1]+=usize::from(discarded(&s,kernel,&data,&hints,present,redirects)!=expected);
            }
        }
    }
    println!("{total} {} {} {} {}",changes[0],changes[1],changes[2],changes[3]);
}
'''
    (d/"loader_probe.rs").write_text(program)
    vectors=Path("oracle/vectors.tsv").read_text()
    (d/"vectors.tsv").write_text(vectors)
    run("rustc","--edition=2021","-O","-Awarnings",d/"loader_probe.rs","-L",d,"-lstatic=regions","-o",d/"loader_probe")
    n,a,b,c,e=map(int,run(d/"loader_probe").split())
    result={"matched":n,"skip_changes":[a,b],"discarded_rust_seed_changes":[c,e]}
    print("Loader adapter",result,flush=True)
    assert n==2*len(vectors.splitlines()) and c==e==0
    if not a or not b: raise SystemExit("Loader adapter ignored a K result (seed B)")
    return result
