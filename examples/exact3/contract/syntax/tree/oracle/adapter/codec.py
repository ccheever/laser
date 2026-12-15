"""Build scratch Rust loan conversions from the lead's frozen K shapes."""
from pathlib import Path
import re
src=Path(__file__).resolve().parent
schema=(src.parents[2]/"shared.lsrk").read_text()
needed={36,37,38,55,56,57,58,59,78,79,80,81,*range(100,110),138,139,140}
out=[(src/"wire.rs").read_text()]
for kind,ty,key,block in re.findall(r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)',schema,re.M):
    if int(key) not in needed:continue
    cases=[]
    if kind=="record":
        fields=[s.strip().split(':')[0] for s in block.splitlines()]
        cases.append(("Self",fields,True))
    else:
        for line in block.splitlines():
            tag,_,sig=line.strip().partition("  // ")
            fields=[field.split()[0] for field in sig.split(", ")] if sig else []
            cases.append(("Self::"+tag,fields,bool(fields and fields[0]!="arg0")))
    unit=not any(fields for _,fields,_ in cases)
    enc=[];dec=[]
    for i,(name,fields,named) in enumerate(cases):
        op,cl=("{","}") if named else ("(",")")
        pattern=name+(op+",".join(fields)+cl if fields else "")
        values=",".join(f"{f}.write(w)" for f in fields)
        result=str(i) if unit else "{let a=["+values+"];w.row("+key+","+str(i)+",&a)}"
        enc.append(pattern+"=>"+result)
        values=",".join((f+":" if named else "")+f"Wire::read(d,a[{j}])" for j,f in enumerate(fields))
        dec.append(str(i)+"=>"+name+(op+values+cl if fields else ""))
    header="let tag=id;" if unit else f"let (tag,a)=d.row(id,{key});"
    out.append("impl Wire for "+ty+" {\nfn write(&self,w:&mut Input)->u64{let _=&w;match self{"+",\n".join(enc)+"}}\nfn read(d:&Output,id:u64)->Self{let _=&d;"+header+"match tag{"+",\n".join(dec)+",_=>unreachable!()}}}\n")
assert len(out)==len(needed)+1
Path("tree_codec.rs").write_text("\n".join(out))
