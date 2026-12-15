"""Project K schema declarations to the public Rust ABI. Keep original tests."""
from pathlib import Path
import os,re
here=Path(__file__).parent
src=Path("engine/wire/src")
b=(src/"budget.rs").read_text()
decl=lambda name: re.search(r'#\[derive[^\n]*\]\npub struct '+name+r' \{[^}]*\}',b)[0]
(src/"budget.rs").write_text(decl('DecodeBudget')+'\n'+decl('BudgetError')+'\n'+(here/'budget.rs').read_text()+'\n'+b[b.index('#[cfg(test)]'):])
schema=(here.parents[1]/'schema.lsrk').read_text()
parts=[(here/'lib.rs').read_text()]
for name,value in re.findall(r'const WIRE_(\w+): u64=(\d+)',schema):
    ty='u16' if name=='VERSION' else 'usize'
    parts.append(f'pub const {name}:{ty}={value};')
for i,(name,body) in enumerate(re.findall(r'sum Wire(\w+):\n((?:\t\w+\n)+)',schema)):
    members=body.split()
    parts.append('#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,PartialOrd,Ord)]\n#[repr(u8)]\npub enum '+name+'{'+','.join(members)+'}')
    entries=','.join("Self::"+v for v in members)
    parts.append(f'impl {name} {{pub fn decode(v:u8)->Result<Self,WireError>{{let i=check(ffi::wire_variant({i},v.into()).unwrap())?; Ok([{entries}][i])}}}}')
enc=[];dec=[];variants=[];width=0
types=dict(zip('1245678',['u8','u16','u32','bool','String','Vec<u8>','u64']))
for tag,kinds,name,body in re.findall(r'const WIRE_FIELDS_(\d+): Slice\[u8\]=b"(\d+)"\nrecord Wire(\w+):\n((?:\t\w+: \w+\n)+)',schema):
    keys=re.findall(r'\t(\w+):',body)
    assert len(keys)==len(kinds)
    width=max(width,len(keys))
    members=[(k,types[c]) for k,c in zip(keys,kinds)]
    parts.append('#[derive(Clone, Debug, PartialEq, Eq)]\npub struct '+name+'{'+','.join(f'pub {k}:{ty}' for k,ty in members)+'}')
    if name!='Envelope': variants.append(f'{name}({name})')
    args=[];fields=[]
    for i,(key,ty) in enumerate(members):
        a=f'm.{key}';v=f'f[{i}]'
        if ty=='String':a=f'pack(&mut d,{a}.as_bytes())';v=f'String::from_utf8(field(&d,{v})).unwrap()'
        elif ty=='Vec<u8>':a=f'pack(&mut d,&{a})';v=f'field(&d,{v})'
        else:a+=' as u64';v+='!=0' if ty=='bool' else ' as _'
        args.append(a);fields.append(key+':'+v)
    expr=f'encode({tag},&['+','.join(args)+'],&d)'
    result=name+'{'+','.join(fields)+'}'
    if name=='Envelope':env_encode='let m=self;'+expr;env_decode=f'let _=tag;Ok({result})'
    else:
        enc.append(f'Self::{name}(m)=>{expr}')
        dec.append(f'{tag}=>Ok(Self::{name}({result}))')
parts.append('#[derive(Clone,Debug,PartialEq,Eq)] pub enum Message{'+','.join(variants)+'}')
for name,write,read,msg in [('Envelope',env_encode,env_decode,'false'),('Message','match self{'+','.join(enc)+'}','match tag{'+','.join(dec)+',_=>unreachable!()}','true')]:
    parts.append(f'''impl {name} {{
        pub fn encode(&self)->Result<Vec<u8>,WireError>{{let mut d=Vec::new();{write}}}
        pub fn decode(s:&[u8],b:&DecodeBudget)->Result<Self,WireError>{{
            let mut f=[0;{width}];let mut d=vec![0;s.len()];
            let tag=check(ffi::wire_decode({msg},s,&b.raw(),&mut f,&mut d).unwrap())?;
            {read}
        }}
    }}''')
(src/'lib.rs').write_text('\n'.join(parts))
