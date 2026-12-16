"""Write-only Rust projection adapted from syntax walk/project and
normalize/marshal_ast. The lower stage carries the same frozen K schema.
No Rust reader or normalization, lookup or ordering algorithm is emitted.
"""
from pathlib import Path
import re
here=Path(__file__).resolve().parent
syntax=here.parents[2]/"vendor/contract/syntax"
schema=(syntax/"shared.lsrk").read_text()
def fields(args):
    depth=0
    start=0
    for i,c in enumerate(args+','):
        depth+=int(c in '(<[')-int(c in ')>]')
        if args and c==',' and depth==0:
            yield args[start:i].strip().split(' ',1)
            start=i+1
def types():
    for form,name,key,body in re.findall(r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)',schema,re.M):
        cases=[]
        if form=="record":
            fs=[]
            for line in body.splitlines():
                field,value=line.strip().split(': ',1)
                fs.append((field.rstrip('_'),value.split('  // ')[-1]))
            cases.append((name,fs))
        else:
            for line in body.splitlines():
                tag,_,sig=line.strip().partition("  // ")
                cases.append((name+'::'+tag,list(fields(sig))))
        yield name,int(key),cases
def pattern(name,fs):
    if not fs:return name
    if fs[0][0]=='arg0':return name+'('+','.join(f for f,t in fs)+')'
    return name+'{'+','.join(f for f,t in fs)+'}'

tuples={name:int(k) for k,name in re.findall(r'^// (\d+) (\(.*\))$',(syntax/'tree/schema.lsrk').read_text(),re.M)}
pairs={173,174,175,177,186,187,188,189,190,191,192,193}
boxed={"Option<usize>":180,"Option<f64>":179,"Option<FetchFailure>":198,"Option<u32>":199,"Option<u16>":200}

def field(f,t):
    if t in boxed:
        return f'{f}.as_ref().map_or(NIL,|x|{{let n=x.write(w);w.row({boxed[t]},0,&[n])}})'
    if t=='Vec<f64>':
        return f'{{let ids={f}.iter().map(|x|index(w.row(179,0,&[x.to_bits()]))).collect::<Vec<_>>();w.list(ids)}}'
    return f'{f}.write(w)'

def encode(ty,body):
    return 'impl Wire for '+ty+'{fn write(&self,w:&mut Input)->u64{'+body+'}}'

def install_document(root):
    module=root/'attribute_document.rs'
    if module.exists(): return
    code=[(here/'document.rs').read_text()]
    for ty,k in tuples.items():
        if k in (175,181,186): continue
        if k in pairs:
            ty='BTreeMap<'+ty[1:-1]+'>'
            body='let ids=self.iter().map(|(k,v)|{let a=[k.write(w),v.write(w)];index(w.row('+str(k)+',0,&a))}).collect();w.list(ids)'
        else:
            fields=','.join(f'self.{i}.write(w)' for i in range(3 if k in (183,184) else 2))
            body='let a=['+fields+'];w.row('+str(k)+',0,&a)'
        code.append(encode(ty,body))
    for name,k,cases in types():
        if k not in {*range(13,110),*range(132,137),*range(138,146),*range(156,166)} or k in (16,17,18,50,60):continue
        unit=len(cases)>1 and not any(fs for _,fs in cases)
        arms=[]
        for tag,(case,fs) in enumerate(cases):
            values=','.join(field(f,t) for f,t in fs)
            body=str(tag) if unit else '{let a=['+values+'];w.row('+str(k)+','+str(tag)+',&a)}'
            arms.append(pattern(case,fs)+'=>'+body)
        body='match self{'+',\n'.join(arms)+'}'
        if name=='Expr':
            body='let row='+body+';if std::ptr::eq(w.cond,self){w.id=Some(index(row));}row'
        code.append(encode(name,body))
    module.write_text('\n'.join(code))
    with (root/'lib.rs').open('a') as f:
        f.write('\n#[allow(missing_docs)]\npub mod attribute_document;\n')
