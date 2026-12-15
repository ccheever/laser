"""Retain Rust declarations and original tests, drop every generated codec body."""
from pathlib import Path
import os,re
here=Path(__file__).parent
src=Path("engine/wire/src")
b=(src/"budget.rs").read_text()
decl=lambda name: re.search(r'#\[derive[^\n]*\]\npub struct '+name+r' \{[^}]*\}',b)[0]
(src/"budget.rs").write_text(decl('DecodeBudget')+'\n'+decl('BudgetError')+'\n'+(here/'budget.rs').read_text()+'\n'+b[b.index('#[cfg(test)]'):])
generated=next((Path(os.environ['CARGO_TARGET_DIR'])/'release/build').glob('exact-engine-wire-*/out/wire.rs')).read_text()
header=generated[:generated.index("struct Reader")]
parts=[(here/'lib.rs').read_text(),header]
for i,x in enumerate(re.finditer(r'#\[derive[^\n]*\]\n#\[repr\(u8\)\]\npub enum (\w+) \{([^}]+)\}',generated)):
    name=x[1]
    parts.append(x[0])
    entries=','.join("Self::"+v for v in re.findall(r'(\w+) = \d+',x[2]))
    parts.append(f'impl {name} {{pub fn decode(v:u8)->Result<Self,WireError>{{let i=check(ffi::wire_variant({i},v.into()).unwrap())?; Ok([{entries}][i])}}}}')
table=(src.parent/'tables/actor_v2.toml').read_text()
ids=dict(re.findall(r'\[message\.(\w+)\]\nid = (\d+)',table))
parts.append(re.search(r'#\[derive[^\n]*\]\npub enum Message \{[^}]+\}',generated)[0])
enc=[];dec=[]
for x in re.finditer(r'#\[derive[^\n]*\]\npub struct (\w+) \{([^}]+)\}',generated):
    parts.append(x[0])
    name=x[1]; tag=ids.get(name,'0')
    args=[];fields=[]
    for i,(key,ty) in enumerate(re.findall(r'pub (\w+): ([^,]+),',x[2])):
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
for name,write,read,msg in [('Envelope',env_encode,env_decode,'false'),('Message','match self{'+','.join(enc)+'}','match tag{'+','.join(dec)+',_=>unreachable!()}','true')]:
    parts.append(f'''impl {name} {{
        pub fn encode(&self)->Result<Vec<u8>,WireError>{{let mut d=Vec::new();{write}}}
        pub fn decode(s:&[u8],b:&DecodeBudget)->Result<Self,WireError>{{
            let mut f=[0;9];let mut d=vec![0;s.len()];
            let tag=check(ffi::wire_decode({msg},s,&b.raw(),&mut f,&mut d).unwrap())?;
            {read}
        }}
    }}''')
(src/'lib.rs').write_text('\n'.join(parts))
