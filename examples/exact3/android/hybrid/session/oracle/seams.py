"""Link the published seam models to this exact joined release archive."""
from pathlib import Path
import os
import re
import subprocess

MODELS="""aborted accent active arm clock continuations error exchanges faces
flags frame handle invokers modal names nodes packets paragraph pending retained rows scripts
sequences visits""".split()

def compile_models(root,work):
    abi=(work/"abi/hybrid.rs").read_text()
    cases=[]
    dispatch=[]
    ids={}
    for name in MODELS:
        path=root/"shared/oracle"/("compare.rs" if name=="nodes" else name+"_compare.rs")
        src=path.read_text()
        prefix='mod k {\n    include!(concat!(env!("AH_ABI"), "/cases.rs"));\n}'
        assert src.count(prefix)==1,name
        body=src.replace(prefix,'').replace("fn main() {","pub fn run() {")
        cases.append("mod "+name+" { use crate::k;\n"+body+"\n}")
        dispatch.append(f'"{name}"=>{name}::run(),')
        for symbol in sorted(set(re.findall(r'k::(ah_\w+)\(',body))):
            if symbol in ids: continue
            index=1+len(ids)
            ids[symbol]=(index,name)
            start=abi.index("pub fn "+symbol+"(")
            brace=abi.index("{",start)+1
            end=abi.index("\n}",brace)
            block=abi[brace:end]
            assert block.count("Ok(out_ret)")==1,symbol
            flip="!out_ret" if "Result<bool," in abi[start:brace] else "out_ret ^ 1"
            # Keep capacity requests intact so that retry makes progress.
            if symbol=="ah_retained_update":
                flip="if out_ret<=1 {out_ret ^ 1} else {out_ret}"
            block=block.replace("Ok(out_ret)",f"Ok(if fault=={index*2+1} {{{flip}}} else {{out_ret}})")
            abi=abi[:brace]+f"""
    let fault=crate::FAULT.load(std::sync::atomic::Ordering::Relaxed);
    if fault=={index*2} {{return Ok(Default::default());}}
"""+block+abi[end:]
    unit=work/"shared_models.rs"
    unit.write_text("mod k {\n"+abi+"\n}\n"+"\n".join(cases)+"""
static FAULT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
fn main(){
    let mut args=std::env::args().skip(1);
    let name=args.next().unwrap();
    FAULT.store(args.next().unwrap().parse().unwrap(),std::sync::atomic::Ordering::Relaxed);
    match name.as_str(){
"""+"\n".join(dispatch)+"_=>unreachable!(),}}\n")
    subprocess.run(["rustc","--edition=2021","-O",unit,"-L",work,
                    "-l","static=fields","-o",work/"shared_models"],cwd=work,check=True)
    return ids

def check(root,work):
    ids=compile_models(root,work)
    binary=work/"shared_models"
    rows={}
    for model in MODELS:
        row=subprocess.check_output([binary,model,"0"],cwd=work,text=True)
        rows[model]=list(map(int,row.split()))
        assert rows[model][0]==1_000_000,model
        print("shared",model,*rows[model],flush=True)
    refused={}
    for symbol,(index,model) in ids.items():
        refused[symbol]=[]
        for bit,kind in enumerate(("skip","replace")):
            p=subprocess.run([binary,model,str(index*2+bit)],cwd=work,
                             stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=30)
            if not p.returncode:
                print("survived",kind,symbol,flush=True)
                continue
            assert p.returncode==101 and b"panicked at" in p.stderr,(symbol,kind,p.stderr[:300])
            refused[symbol].append(kind)
    gaps=[s for s,out in refused.items() if len(out)!=2]
    print("shared controls",len(refused),"gaps",gaps,flush=True)
    return dict(models=rows,refused=refused,gaps=gaps,
                command="rustc -O --edition=2021 shared_models.rs -L . -l static=fields")
