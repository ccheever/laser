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
parts=[source,'''include!(concat!(env!("K_ABI"), "/style.rs"));
use serde_json::{json,Value,value::RawValue};
fn codec(root:u32,input:&str)->Result<String,&'static str>{
    let mut b=vec![0;input.len()];
    let mut t=vec![0;4*input.len()+4];
    let mut out=vec![0;input.len()*8+128];
    let n=ffi::style_codec(root,input.as_bytes(),&mut b,&mut t,&mut out).unwrap();
    if n==0 || n==u32::MAX{return Err("invalid style record")}
    out.truncate(n as usize);
    Ok(String::from_utf8(out).unwrap())
}
''']
def fields(body):
    return re.findall(r'(?:pub )?(\w+): [^,\n]+,',body)
def unpack(keys):
    return ','.join(f'{k}:serde_json::from_value(v["{k}"].take()).map_err(serde::de::Error::custom)?' for k in keys)
for idx,name in enumerate(['StyleValue','StyleOrigin','DefaultOwner','StyleRange','SelectedDeclaration','SelectionInput','OmittedReader'],1):
    body=re.search(r'pub (struct|enum) '+name+r' \{(.*?)\n\}',source,re.S)[2]
    if 'struct '+name in source:
        keys=fields(body)
        enc='json!({'+','.join(f'"{k}":&self.{k}' for k in keys)+'})'
        dec='Self{'+unpack(keys)+'}'
    else:
        write=[]; read=[]
        for variant,data in re.findall(r'(\w+)(?: \{([^}]*)\})?,',body):
            tag='"'+re.sub(r'(?<!^)(?=[A-Z])','_',variant).lower()+'"'
            keys=fields(data)
            if not keys:
                write.append(f'Self::{variant}=>json!({tag})')
                read.append(f'{tag}=>Self::{variant}')
            else:
                write.append('Self::'+variant+'{'+','.join(keys)+'}=>json!({"kind":'+tag+','+','.join(f'"{k}":{k}' for k in keys)+'})')
                read.append(tag+'=>Self::'+variant+'{'+unpack(keys)+'}')
        enc='match self{'+','.join(write)+'}'
        val='v' if name=='DefaultOwner' else 'v["kind"]'
        dec='match '+val+'.as_str().unwrap(){'+','.join(read)+',_=>unreachable!()}'
    parts.append(f'''
impl Serialize for {name} {{
 fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{{
  let v={enc};
  let result=codec({idx},&v.to_string()).map_err(serde::ser::Error::custom)?;
  RawValue::from_string(result).unwrap().serialize(s)
 }}
}}
impl<'de> Deserialize<'de> for {name} {{
 fn deserialize<D:serde::Deserializer<'de>>(d:D)->Result<Self,D::Error>{{
  let input=Box::<RawValue>::deserialize(d)?;
  let result=codec({idx},input.get()).map_err(serde::de::Error::custom)?;
  #[allow(unused_mut)]
  let mut v:Value=serde_json::from_str(&result).unwrap();
  Ok({dec})
 }}
}}''')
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
