from pathlib import Path
import shutil, os
root = Path(os.environ["RUST_TREE"])
s = Path(os.environ["S"])
here = Path(__file__).parent
work = s/"integrated"
work.mkdir(exist_ok=True)
store=root/"store"
members=["api","collection-api","collection","memory","files","web","sqlite"]
for name in members:
    dest=work/name
    src=store/name
    dest.mkdir(exist_ok=True)
    manifest=(src/"Cargo.toml").read_text()
    if name in ["sqlite","web"]:
        manifest=manifest.split("[dev-dependencies]")[0].split("[target.'cfg(not(target_arch = \"wasm32\"))'.dev-dependencies]")[0]
    if name=="collection-api":
        manifest=manifest.replace('[dependencies]', '[dependencies]\nca-boundary = {path="../boundary"}')
        shutil.copytree(src/"src",dest/"src",dirs_exist_ok=True)
    elif not (dest/"src").exists(): (dest/"src").symlink_to(src/"src")
    if name in ["collection-api","collection"] and not (dest/"tests").exists():
        (dest/"tests").symlink_to(src/"tests")
    (dest/"Cargo.toml").write_text(manifest)
(work/"Cargo.toml").write_text('''[workspace]
resolver="2"
members=["api","memory","files","web","sqlite","collection-api","collection","boundary"]
[workspace.package]
version="0.1.0"
license="MIT"
edition="2021"
''')
shutil.copyfile(root/"Cargo.lock",work/"Cargo.lock")
boundary=work/"boundary"
boundary.mkdir(exist_ok=True)
(boundary/"Cargo.toml").write_text('''[package]
name="ca-boundary"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
''')
shutil.copyfile(s/"native/collection.rs",boundary/"lib.rs")
(boundary/"build.rs").write_text('''fn main(){
 println!("cargo:rustc-link-search=native={}/native",std::env::var("S").unwrap());
 println!("cargo:rustc-link-lib=static=collection");
}
''')
p=work/"collection-api/src"
(p/"source/number.rs").unlink()
digest=p/"digest.rs"
digest.write_text((here/"digest.rs").read_text()+'\n#[cfg(test)]'+digest.read_text().split('#[cfg(test)]',1)[1])
schema=p/"schema.rs"
schema.write_text(schema.read_text().split("    fn validate_owners")[0].replace('use crate::ordered::{Map, Set};','').replace('Descriptor, Holding,','Descriptor,')+(here/"schema.rs").read_text())
def replace_between(path,start,end,new):
    body=path.read_text()
    path.write_text(body[:body.index(start)]+new+'\n'+body[body.index(end,body.index(start)):])
replace_between(schema,'impl fmt::Display','impl std::error',(here/'display.rs').read_text())
shutil.copyfile(here/'validate.rs',p/'validate.rs')
replace_between(p/'evolution.rs','pub fn validate_permanent_field_numbers','#[cfg(test)]',(here/'evolution.rs').read_text())
replace_between(p/'origin.rs','pub fn collection_id','/// Check the origin declaration','''pub fn collection_id(app_id:&str,name:&str)->Result<CollectionId,Invalid>{
    ca_boundary::ffi::ca_origin_id(app_id.as_bytes(),name.as_bytes()).unwrap().try_into().map_err(|_|Invalid::Length)
}''')
replace_between(p/'apart.rs','pub fn field_key','/// The values a whole-row','''pub fn field_key(record:&[u8],number:u32)->Vec<u8>{
    let n=u32::try_from(record.len()).ok().and_then(|n|n.checked_add(4)).expect("field key exceeds the K ABI");
    let mut dst=vec![0;n as usize];
    let code=ca_boundary::ffi::ca_field_name(record,number,&mut dst).unwrap();
    bounds(code.into(),record.len() as u64,6);
    assert_eq!(code,0);
    dst
}''')
evolution=p/"evolution.rs"
evolution.write_text(evolution.read_text().replace(", Scalar,",",").replace(
    "use std::collections::BTreeMap;", "#[cfg(test)]\nuse crate::Scalar;"))
origin=p/"origin.rs"
origin.write_text(origin.read_text().replace("use sha2::{Digest, Sha256};\n",""))
lib=p/'lib.rs'
lib.write_text(lib.read_text().split('fn require(')[0]+(here/'lib.rs').read_text())
replace_between(evolution,'impl DurabilityClass {','/// Directional','')
replace_between(evolution,'    pub const fn is_valid','/// Persisted-state','}')

shutil.copyfile(here/'transport.rs',p/'transport.rs')
with lib.open('a') as f:f.write('\nmod transport;\n')

desc=p/'descriptor.rs'
desc.write_text(desc.read_text().split("impl Descriptor<'_>")[0].replace("use crate::wire::canonical;","")+(here/'descriptor.rs').read_text())

from records import replace_records
replace_records(p,here)

apart=p/'apart.rs'
apart.write_text(apart.read_text().split('fn validate(schema:')[0].replace('use crate::wire::Wire;', '').replace('store_refusal, ','').replace('const SUMMARY_TAG: u8 = 7;', '')+(here/'apart.rs').read_text())

source=p/'source.rs'
raw=source.read_text()
source.write_text(raw[raw.index('/// A borrowed view'):raw.index('/// Owns the field layout')]+(here/'source.rs').read_text()+raw[raw.index('#[cfg(test)]\nmod tests'):])

from ordered import replace_ordered
replace_ordered(p,here)

replace_between(origin,'impl fmt::Display for OriginRefusal','impl std::error','')
replace_between(origin,'impl fmt::Display for StoreWhy','/// Rows at the head','')
origin.write_text(origin.read_text().split('/// Check the origin declaration')[0].replace('use std::{collections::BTreeMap, fmt};','use std::fmt;').replace('{Epoch, MAX_BATCH_BYTES}','Epoch')+(here/'origin.rs').read_text())
# Instrument the generated ABI only in the scratch adapter. A selected
# entry returns a neutral result without touching K or the output lease.
import re,json
calls=set()
for file in p.rglob('*.rs'):
    calls.update(re.findall(r'ca_boundary::ffi::(ca_\w+)\(',file.read_text()))
binding=boundary/'lib.rs'
text=binding.read_text()
for call in sorted(calls):
    signature=re.search(r'pub fn '+call+r'\(.*?\) -> Result<(\w+), LaserError> \{',text)
    assert signature,call
    value={'bool':'false','u32':'0','u64':'0'}[signature[1]]
    insertion=signature.end()
    text=text[:insertion]+f'''
static BYPASS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
if *BYPASS.get_or_init(|| std::env::var("CA_SKIP").as_deref()==Ok("{call}")) {{
    return Ok({value});
}}
'''+text[insertion:]
binding.write_text(text)
(s/'entries.json').write_text(json.dumps(sorted(calls)))
