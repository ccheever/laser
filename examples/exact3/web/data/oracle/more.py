from pathlib import Path

def install(web,replace,part):
    p=web/'src/app_data_esm.rs'
    s=p.read_text().replace('use crate::{plan::Plan','use super::k;\nuse crate::{plan::Plan')
    file_map=Path('../shared/adapter/file_map.rs').read_text()
    s+='\nmod file_map {\n'+file_map+'\n}\n'+part('files')
    s=s.replace('assets.append(&mut self.assets);',"""*assets=data_files(&file_map::flat(assets),&file_map::flat(&std::mem::take(&mut self.assets)));""")
    s=s.replace('let mut inputs = Inputs::new();','let mut inputs = Vec::new();')
    s=s.replace('inputs.insert(name, bytes);','file_row(&mut inputs,&name,&bytes);')
    s=s.replace('        inputs,\n        AppModule {','        data_files(&[],&inputs),\n        AppModule {')
    s=replace(s,'            assets: modules','        },\n    ))',"""            assets: {
                let mut rows=Vec::new();
                for (i,(js,_)) in modules.iter().enumerate() {
                    file_row(&mut rows,&path(i),js.as_bytes());
                }
                data_files(&[],&rows)
            },
""")
    s=replace(s,'    let mut digest = Sha256::new();','    Ok((',part('assets'))
    s=s.replace('use sha2::{Digest, Sha256};','')
    s=replace(s,'const FORBIDDEN_GLOBALS:', '#[derive(Clone, Default)]','')
    s=s.replace('FORBIDDEN_GLOBALS.contains(&ident)','k::web_data_forbidden(ident.as_bytes(),true).unwrap()')
    s=s.replace('!self.asset_path.is_empty() || !self.exports.is_empty()', 'k::web_data_enabled(self.asset_path.len() as u32,self.exports.len() as u32).unwrap()')
    s=replace(s,'    use std::io::Read;', 'pub(crate) type Inputs',part('read'))
    s=replace(s,'    if !(name.starts_with(', '/// Link native ESM',part('import'))
    s=s.replace('if specifier.starts_with("local/") {','if k::web_data_import(specifier.as_bytes(),false,&[]).unwrap()==1 {')
    s=s.replace('let grouped = !local && required.len() > 1;', 'let mode=k::web_data_module_mode(local,required.len() as u32).unwrap(); let grouped=mode==1;')
    s=s.replace('    if local {\n        use exact_js_ts_build', '    if mode==2 {\n        use exact_js_ts_build')
    s=replace(s,'    matches!(\n        name,\n        "constructor"','fn is_math_ident','    k::web_data_forbidden(name.as_bytes(),false).unwrap()\n}\n')
    s=replace(s,'    let mut edits: Vec<','/// Express a Contract',part('apply'))
    s=replace(s,'    if depth > 32 {','pub(crate) fn source_arguments',part('encode'))
    s=s.replace('self.exports.contains(name)', '''{
            let (store,spans)=name_rows(self.exports.iter(),std::iter::once(name));
            k::web_data_page_calls(&store,&spans,self.exports.len() as u32).unwrap()==1
        }''')
    s=replace(s,'pub(crate) fn page_calls(', '/// Emit the `resources[i]`',part('selection'))
    s=replace(s,'    let wrapped = Plan::new(plan);','        let member = crate::resource::sources::family_member',part('admit'))
    s=replace(s,'    let deferred = if','/// Emit the lazy ESM',part('resource'))
    s=replace(s,'pub(crate) fn runtime(', '/// Check that all',part('esm'))
    assert s.count('data_files(&')==3 and 'assets.append(' not in s and 'inputs.insert(' not in s
    p.write_text(s.replace('    mut remove: Vec','    remove: Vec'))
    p=web/'src/app_data_rust.rs'
    s=p.read_text().replace('use super::rust_plan','use super::k;\nuse super::rust_plan')
    s=replace(s,'    let mut child = evaluator(app)?','    let mut response = output.stdout',part('invoke'))
    s=replace(s,'    let mut response = output.stdout','    let plan = exact_plan::Plan::decode',part('protocol'))
    s=replace(s,'    let mut d = Diagnostic::new(', 'pub(super) fn specialize(',part('report'))
    s=s.replace('use exact_diag::{Applicability, Class, Diagnostic, Fix, Id, Severity};','use exact_diag::Diagnostic;')
    s=s.replace('if let Some(executable) = std::env::var_os("EXACT_WEB_BAKE") {','''let explicit=std::env::var_os("EXACT_WEB_BAKE");
    let root=std::env::var_os("EXACT_TOOLCHAIN_ROOT");
    let choice=k::web_data_evaluator(explicit.is_some(),cfg!(feature="packed-toolchain"),root.is_some()).unwrap();
    if choice==1 {
        let executable=explicit.unwrap();''').replace('if let Some(root) = std::env::var_os("EXACT_TOOLCHAIN_ROOT") {','if choice==2 {let root=root.unwrap();')
    s=s.replace('fn protocol(error:', '''fn protocol_message(spawn:bool,s:String)->String{
    let mut bytes=vec![0;s.len()+64];
    let n=k::web_data_protocol_message(spawn,s.as_bytes(),&mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}
fn protocol(error:''').replace('format!("Evaluator exchange failed: {error}")','protocol_message(false,error.to_string())').replace('format!("Cannot start exact-web-bake: {error}")','protocol_message(true,error.to_string())')
    p.write_text(s)
    p=web/'src/app_data_types.rs'
    p.write_text(p.read_text().split('pub(crate) fn check(')[0]+'use super::k;\n'+part('type_sources')+part('types'))
