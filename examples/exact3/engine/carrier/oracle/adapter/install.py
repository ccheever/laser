"""Install only in the temporary workspace. Keep unported build code visible."""
from pathlib import Path
here=Path(__file__).parent
p=Path('src/build.rs')
s=p.read_text().replace('use sha2::{Digest, Sha256};','use crate::ffi;')
def replace(a,b,text):
    global s
    i=s.index(a)
    s=s[:i]+text+'\n'+s[s.index(b,i):]
replace('    let key = Sha256','    Ok(target','''    let mut hash=CacheKey::default();
    hash.update(3,app.as_os_str().as_encoded_bytes());
    hash.update(3,&[0]);
    hash.update(3,data.as_os_str().as_encoded_bytes());
    let key=hash.finish();''')
s=s.replace('{key:x}','{key}')
replace('fn build_cached(', '/// Locate the unit',(here/'cache.inc').read_text())
replace('fn source(lib:', '/// The tree', '''fn source(lib:&str)->Result<String,String>{
    crate::extent(lib.len(),1,0)?;
    let mut span=[0;2];
    let n=ffi::ec_source(lib.as_bytes(),&mut span).unwrap();
    match n{
        1=>Ok(lib[span[0] as usize..span[1] as usize].into()),
        _=>Err(format!("data/src/lib.rs implements DataSource {n} times, not once; {FIX}"))
    }
}''')
replace('fn carrier_build_environment(', 'fn hash_cargo_configs(', '''fn carrier_build_environment(name:&OsStr)->bool{
    ffi::ec_env(name.as_encoded_bytes()).unwrap()
}''')
replace('        let name_str = name.to_string_lossy();','        let path = entry.path();','''        if ffi::ec_entry(name.as_encoded_bytes(),2,false).unwrap()==0{continue}''')
replace('#[derive(Default)]\nstruct CacheKey','#[cfg(test)]',(here/'digest.inc').read_text())
replace('fn carrier_manifest(', 'fn build_cached(', (here/'manifest.inc').read_text())
replace('/// The package a manifest names.', 'fn source(lib:', '')
replace('/// The tree', '#[allow(clippy::too_many_arguments)]', '')
replace('/// Local path dependencies', 'struct CacheKey(', '')
replace('fn hash_crate_graph(', 'struct CacheKey(', (here/'graph.inc').read_text())
replace('        let serve = if drawing', '        for kept in', '''        let mut main=vec![0;crate::extent(source.len(),1,96)?];
        let n=ffi::ec_main(drawing,source.as_bytes(),&mut main).unwrap();
        write("main.rs",std::str::from_utf8(&main[..n as usize]).unwrap())?;''')
replace('        if !output.status.success()', 'fn manifest_part(', (here/'cargo.inc').read_text())
s=s.replace('let mut seen = BTreeSet::new();','let mut seen = Paths::new();').replace('if seen.insert(dir.clone())','if seen.add(dir.clone())')
s=s.replace('use std::collections::{BTreeMap, BTreeSet, VecDeque};','use std::collections::BTreeMap;')
replace('pub fn drawing_module(', 'fn source(lib:', (here/'module.inc').read_text())
replace('        let mut cargo = Command::new', '        if !output.status.success()', '        let output=cargo_build(drawing,dir,target)?;')
s=s.replace('for kept in ["Cargo.lock", "rust-toolchain.toml"] {','for name in (1..3).map(input_name) { let kept=name.as_str();')
s=s.replace('for kept in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"] {','for name in (0..3).map(input_name) { let kept=name.as_str();')
s=s.replace('for file in ["config", "config.toml"] {','for file in (3..5).map(input_name) {')
replace('                Err(error)\n                    if matches!', '            }\n        }\n    }\n    Ok(())', '''                Err(error)=>{
                    let errno=match error.kind(){
                        std::io::ErrorKind::NotFound=>1,
                        std::io::ErrorKind::NotADirectory=>2,
                        _=>3
                    };
                    if ffi::ec_config(errno).unwrap()==2{return Err(format!("{}: {error}",path.display()))}
                }''')
p.write_text(s)
