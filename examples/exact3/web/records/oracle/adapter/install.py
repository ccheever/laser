"""Install generated FFI as a separate crate, keeping web's forbid(unsafe_code)."""
from pathlib import Path
import shutil

def install(tree, abi, run):
    src = tree/'web/src'
    package = tree/'web/records-k'
    package.mkdir()
    (package/'Cargo.toml').write_text('''[package]
name = "web-records-k"
version = "0.0.0"
edition = "2021"
[lib]
path = "lib.rs"
''')
    shutil.copy(abi/'records.rs',package/'lib.rs')
    shutil.copy(abi.parent/'librecords.a',package/'librecords.a')
    (package/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-changed=librecords.a");
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=records");
}
''')
    manifest = tree/'web/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nweb-records-k = { path = "records-k" }'))
    lock = tree/'Cargo.lock'
    s = lock.read_text()
    i = s.index('dependencies = [',s.index('name = "exact-static-web"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "web-records-k",'+s[i:]+'\n[[package]]\nname = "web-records-k"\nversion = "0.0.0"\n')
    directory=Path(__file__).parent
    diag=src/'diagnostic.rs'
    catalog=abi/'catalog.rs'
    catalog.write_text((abi/'records.rs').read_text()+(directory/'catalog.rs').read_text())
    run(['rustc','--edition=2021',catalog,'-L',abi.parent,'-lstatic=records','-o',abi/'catalog'])
    ids=run([abi/'catalog'],capture=True).stdout
    diag.write_text(ids+(directory/'diagnostic.rs').read_text()+(directory/'carrier.rs').read_text())
    path=src/'provenance.rs'
    p=path.read_text()
    def replace(start,end,body):
        nonlocal p
        i=p.index(start)
        p=p[:i]+body+'\n'+p[p.index(end,i):]
    p=p.replace('format!("Node {node} has no compiler source range")','source_message(3,"",node)')
    replace('pub(crate) fn location(','/// Read the same plan',(directory/'ranges.rs').read_text())
    p=p.replace('((action as u64) << 32) | pc as u64','k::web_records_write_key(action as u32,pc as u32).unwrap()')
    replace('    let (start, end) = contract::edits::span_byte_range','pub(crate) fn command','''
    let mut row = [0;4];
    if !k::web_records_binding(text.as_bytes(),span.line,span.col,span.end_col,&mut row).unwrap() {return None;}
    let r = unpack(display(file,app).ok()?.into_owned(),row);
    Some((text.get(r.start..r.end)?,r))
}
''')
    replace('pub fn why(', 'pub(crate) fn range(', (directory/'why.rs').read_text())
    path.write_text(p)
    shutil.copy(directory/'receipt.rs',src/'build_record.rs')
    replace('    use exact_kernel_style::StyleId::{BoxShadow','pub(crate) fn sites(', '''    k::web_records_site_css(id as u32).unwrap()
}
''')
    shared=Path('../shared/adapter/plan_view.rs').resolve()
    replace('    let mut sites = plan','            let at = table', """    let view = records_view::view(plan);
    let ordinals = records_view::baked(plan.regions.len(),
        plan.baked_arms().iter().map(|(r,&i)| (r.0 as usize,i)));
    let mut sites = (0..plan.nodes.len()).map(|id| {
            let css=crate::diagnostic::bytes(|dst| k::web_records_plan(
                &view.nodes,&view.regions,&view.arms,&view.bindings,&ordinals,id as u32,dst));
            if css.is_empty() {return Ok(serde_json::Value::Null);}
""")
    replace('            let mut site = serde_json::json!', '        })\n        .collect::<Result<Vec<_>', '''            let position = serde_json::to_vec(&at.position).unwrap();
            let origins = serde_json::to_vec(&style_origins(&table,plan,map,id)).unwrap();
            let data = crate::diagnostic::bytes(|dst| k::web_records_sites(
                true,session_selection,id as u32,at.path.as_bytes(),&position,&origins,&css,
                at.range[0].into(),at.range[1].into(),dst));
            Ok(serde_json::from_slice::<serde_json::Value>(&data).unwrap())
''')
    replace('        let origin = if let Some(s)', '    }\n    let mut tokens', '''        let value = |tag| table.get(tag,key).map(|s|range(s).to_string()).unwrap_or_default();
        let data = crate::diagnostic::bytes(|dst| k::web_records_origin(
            value(3).as_bytes(),value(4).as_bytes(),value(7).as_bytes(),value(5).as_bytes(),dst));
        if !data.is_empty(){
            origins.insert(row.name().into(),serde_json::from_slice(&data).unwrap());
        }
''')
    p=p[:p.index('    let Some(records) = selections.rows')] + '''
    let Some(data)=fields(selections,id,scope)? else {return Ok(None)};
    let bytes=crate::diagnostic::bytes(|dst| k::web_records_expression(&data,dst));
    Ok(Some(String::from_utf8(bytes).unwrap()))
}
''' + (directory.parent/'fields.rs').read_text()
    replace('    path.strip_prefix(app).map_err', '/// Required inputs', '''    let n=k::web_records_path(raw(app),raw(path),false).unwrap();
    if n<0 {
        return Err(input_error(0,&path.to_string_lossy(),""));
    }
    let end=k::web_records_path_end(raw(path),n as u32,false).unwrap();
    Ok(Path::new(std::ffi::OsStr::from_bytes(&raw(path)[n as usize..end as usize])))
}
''')
    replace('    if name.extension()', '#[cfg(test)]','''    let keep=|absent|k::web_records_consulted(raw(name),absent).unwrap();
    if keep(true) { return Ok(Some(name)); }
    let mut owner=crate::diagnostic::Effects::new(4);
    let status=match path.try_exists(){Ok(true)=>0,Ok(false)=>1,Err(_)=>2};
    owner.complete(status,0);
    assert_eq!(owner.op,0);
    Ok(keep(owner.status()==1).then_some(name))
}
fn input_error(op:u32,name:&str,error:&str)->Box<Diagnostic>{
    let mut msg=vec![0;name.len()+error.len()+128];
    let json=crate::diagnostic::bytes(|dst| k::web_records_input_error(op,name.as_bytes(),error.as_bytes(),&mut msg,dst));
    crate::diagnostic::unpack(&json).into()
}
pub(crate) fn read_input(path:&Path,name:&str)->Result<Vec<u8>,Box<Diagnostic>>{
    let (ok,data)=crate::diagnostic::Effects::new(3).read(path);
    if ok {Ok(data)} else {Err(input_error(1,name,std::str::from_utf8(&data).unwrap()))}
}
''')
    # The unmodified provenance tests deserialize the emitted table.
    # The publication and query paths use K in all configurations.
    p=p.replace('use serde::{Deserialize, Serialize};','#[cfg(test)] use serde::Deserialize;')
    p=p.replace('#[derive(Clone, Debug, Serialize, Deserialize)]',
                '#[derive(Clone, Debug)]\n#[cfg_attr(test, derive(Deserialize))]')
    assert 'derive(Deserialize)' in p
    import json
    path.write_text(p+f'\n#[path={json.dumps(str(shared))}] mod records_view;\n'+(directory/'table.rs').read_text())
    publisher=src/'lib.rs'
    code=publisher.read_text()
    old='''serde_json::to_vec(&table)
                .map_err(|e| refusal(diagnostic::IO, e.to_string(), "Rebuild the site"))?'''
    assert code.count(old)==1
    files=Path('../shared/adapter/file_map.rs').resolve()
    code=code.replace(old,'provenance::encode(&table)')
    publisher.write_text(code+f'\n#[allow(dead_code)] #[path={json.dumps(str(files))}] mod records_files;\n')
