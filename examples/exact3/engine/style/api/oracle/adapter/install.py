"""Project typed Rust values at the JSON boundary. No serde derives survive."""
import re
from pathlib import Path

root=Path('engine/style/api')
with (root/'Cargo.toml').open('a') as f:
    f.write('serde_json = {version="1", features=["raw_value"]}\n')
p=root/'src/lib.rs'
source=p.read_text()
source=re.sub(r'\s*#\[serde\([^\n]+','',source).replace(', Serialize, Deserialize','')
source=re.sub(r' *///[^\n]*','',source)
parts=[source,Path(__file__).with_name("cells.rs").read_text()]
# ABI discriminants. K owns all serialized names and optional-field rules.
tags=dict(Authored=8,Shared=9,Token=2,Omitted=10,ComponentDefault=16,
          Inherited=11,Default=12,Condition=13,State=14,Mode=15)
def fields(body):
    return re.findall(r'(?:pub )?(\w+): [^,\n]+,',body)
def unpack(keys):
    return ','.join(k+':'+('if head.count==4{None}else{Project::get(b)}' if k=='selection' else 'Project::get(b)') for k in keys)
for idx,name in enumerate(['StyleValue','StyleOrigin','DefaultOwner','StyleRange','SelectedDeclaration','SelectionInput','OmittedReader'],1):
    body=re.search(r'pub (struct|enum) '+name+r' \{(.*?)\n\}',source,re.S)[2]
    if 'struct '+name in source:
        keys=fields(body)
        enc=f'b.rows.push(cell({idx},{len(keys)},0));'+''.join('self.'+k+'.put(b);' for k in keys)
        dec='Self{'+unpack(keys)+'}'
    elif idx==3:
        enc='b.rows.push(cell(3,0,*self as u64));'
        dec='[Self::Platform,Self::Css][head.value as usize]'
    else:
        write=[]; read=[]
        for variant,data in re.findall(r'(\w+) \{([^}]*)\},',body):
            keys=fields(data)
            tag=tags[variant]
            put=f'b.rows.push(cell({tag},{len(keys)},0));'+''.join(k+'.put(b);' for k in keys)
            write.append('Self::'+variant+'{'+','.join(keys)+'}=>{'+put+'}')
            read.append(str(tag)+'=>Self::'+variant+'{'+unpack(keys)+'}')
        enc='match self{'+','.join(write)+'}'
        dec='match head.tag{'+','.join(read)+',_=>unreachable!()}'
    parts.append(f"""
impl Project for {name} {{
 fn put(&self,b:&mut Buffer){{{enc}}}
 fn get(b:&mut Buffer)->Self{{let head=b.take();let _=head;{dec}}}
}}
impl Serialize for {name} {{
 fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{{
  let mut b=Buffer::default();
  self.put(&mut b);
  b.encode().map_err(serde::ser::Error::custom)?.serialize(s)
 }}
}}
impl<'de> Deserialize<'de> for {name} {{
 fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{{
  let input=Box::<RawValue>::deserialize(d)?;
  let mut b=Buffer::decode({idx},input.get().as_bytes()).map_err(serde::de::Error::custom)?;
  Ok(Self::get(&mut b))
 }}
}}""")
p.write_text('\n'.join(parts))
# Additional consumer exercise, separate from the existing tests.
test=Path('session/host/tests/k_style.rs')
test.write_text(r'''
#[test]
fn host_style_round_trip(){
 let input=r#"{"style_trace":[{"node":0,"property":"width","value":"1","origin":{"kind":"token","name":"t","binding":{"kind":"default","owner":"css"},"links":[]},"selection":{"candidates":[],"winner":null,"inputs":[]}}]}"#;
 let a:exact_session_host::Answered=serde_json::from_str(input).unwrap();
 assert_eq!(serde_json::to_string(&a).unwrap(),input);
}
''')
