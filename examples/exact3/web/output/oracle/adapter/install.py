from pathlib import Path as P
import os,re,shutil

def install(tree,rust,work):
    adapter=P(__file__).parent
    pkg=tree/'web/output-k'
    pkg.mkdir(exist_ok=True)
    # Cargo caches build script paths across copies of a workspace.
    import hashlib
    version='0.0.'+str(int(hashlib.sha256(str(pkg.resolve()).encode()).hexdigest()[:12],16))
    (pkg/'Cargo.toml').write_text('[package]\nname="web-output-k"\nversion="'+version+'"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (pkg/'build.rs').write_text('''fn main(){
        println!("cargo:rerun-if-changed=liboutput.a");
        println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
        println!("cargo:rustc-link-lib=static=output");
    }''')
    shutil.copy(work/'liboutput.a',pkg)
    def observe(m):
        return m[0]+'\n    crate::output_observe("'+m[1]+'");'
    abi=(work/'output.rs').read_text()
    abi,count=re.subn(r'pub fn (web_\w+)\([^\n]+\{[^}]*?let st = unsafe \{[^\n]+\n    LaserError::from_status\(st\)\?;',observe,abi)
    assert count==abi.count('pub fn web_')
    shared=(P('../shared/adapter/file_map.rs')).resolve(strict=True)
    (pkg/'lib.rs').write_text(abi+'\n#[path="'+str(shared)+'"] pub mod file_map;\n'+'\n'+(adapter/'trace.rs').read_text())
    (tree/'web/Cargo.toml').write_text((rust/'web/Cargo.toml').read_text().replace('[dependencies]','[dependencies]\nweb-output-k={path="output-k"}'))
    s=(rust/'Cargo.lock').read_text()
    i=s.index('dependencies = [',s.index('name = "exact-static-web"'))+len('dependencies = [')
    (tree/'Cargo.lock').write_text(s[:i]+'\n "web-output-k",'+s[i:]+'\n[[package]]\nname = "web-output-k"\nversion = "'+version+'"\n')
    src=tree/'web/src'
    def original(name): return (rust/'web/src'/name).read_text()
    def read(name): return (adapter/name).read_text()
    s=original('output.rs')
    def replace(a,b,new):
        nonlocal s
        i=s.index(a)
        s=s[:i]+new+s[s.index(b,i):]
    replace('pub(crate) fn plan_has_tabpanel','#[cfg(test)]',read('doc.rs'))
    replace('/// The name a case','pub(crate) fn publish_recorded','')
    replace('    let mut assets: BTreeMap','#[cfg(test)]\nmod tests',read('publish.rs'))
    (src/'output.rs').write_text(s.replace('BTreeMap, BTreeSet','BTreeMap').replace('use crate::projection::{escape, Page};','use crate::projection::Page;').replace('use sha2::{Digest, Sha256};','').replace('use serde_json::json;',''))
    s=original('output_measure.rs')
    replace('    if blobs.is_empty()', '/// Count the quality-',read('measure.rs'))
    s=s.replace('use std::sync::atomic::{AtomicUsize, Ordering};','')
    replace('        .map_err(|e| {','    let mut encoder =','        .map_err(|e|codec_error(true,e))?;\n')
    s=s[:s.index('        .map_err(|e| {')]+'        .map_err(|e|codec_error(false,e))\n}\n'
    s=s.replace('    let encoder =','    let params=web_output_k::web_brotli_bytes(0).unwrap();\n    let encoder =').replace('Quality::best()', 'Quality::new((params>>8) as _).unwrap()').replace('WindowSize::new(22)','WindowSize::new((params&255) as _)')
    (src/'output_measure.rs').write_text(s)
    local=read('local.rs')
    # R9: the integrated build holds no Rust checker that could answer instead of K.
    for body in ['fn tokens(','fn literal(','fn regex_after(','mutation.js','BTreeSet']:
        assert body not in local,body
    (src/'local_delivery.rs').write_text(local)
    s=original('delivery.rs')
    s=s[:s.index('/// Computes the relative')]+s[s.index('pub(crate) fn attach_prepared'):].split('\n')[0]+'\n'+read('delivery.rs')
    s=s.replace('const DELIVERY_JS: &str = include_str!("delivery.js");','')
    replace('    if is_fragment','    let raw =','''    let mut path=[0;13];
    if web_output_k::web_delivery_prepare(is_fragment,0,&mut path).unwrap()==0{return Ok(None)}
    let Some(canonical)=prepare(app_dir)? else{return Ok(None)};
    let frame=crate::output::bytes(|dst|web_output_k::web_delivery_prepare_for_build(&canonical,dst));
    digest.update(frame);
    Ok(Some(canonical))
}
pub(crate) fn prepare(app_dir:&Path)->Result<Option<Vec<u8>>,Box<Diagnostic>> {
    let mut path=[0;13];
    let n=web_output_k::web_delivery_prepare(false,0,&mut path).unwrap();
    let config_path=app_dir.join(std::str::from_utf8(&path[..n as usize]).unwrap());
    if web_output_k::web_delivery_prepare(false,1+config_path.is_file() as u32,&mut path).unwrap()==0{return Ok(None)}
''')
    replace('    let raw =', '    let canonical = serde_json','''    fn failure(read:bool,err:impl ToString)->Box<Diagnostic>{
        let detail=err.to_string();
        let render=|help|String::from_utf8(crate::output::bytes(|dst|
            web_output_k::web_output_delivery_error(read,help,detail.as_bytes(),dst))).unwrap();
        refusal(IO,render(false),render(true)).into()
    }
    let raw=std::fs::read(config_path).map_err(|e|failure(true,e))?;
    let (cfg,_)=DeliveryBootstrap::parse_and_validate(&raw).map_err(|e|failure(false,e))?;
''')
    replace('    let canonical = serde_json', '    Ok(Some(canonical))',read('config.rs'))
    (src/'delivery.rs').write_text(s)
    s=original('agent_manifest.rs').replace('usage, INPUT, IO','usage, INPUT')
    replace('    if options.fragment','    build_for(','''    let flags=output::bytes(|dst|match recording{
        None=>web_output_k::web_build_with_agent_manifest(options.fragment.is_some(),dst),
        Some(_)=>web_output_k::web_build_recorded_with_agent_manifest(options.fragment.is_some(),true,dst)
    });
    if flags.len()!=5{return usage(String::from_utf8(flags).unwrap())}
    let mut census=census::Census::default();
    census.agent_manifest=flags[0]!=0;
    let cold=match flags[1] {0=>ColdEntries::Automatic,_=>unreachable!()};
    let transport=match flags[2] {0=>drawing::Transport::Worker,_=>unreachable!()};
    let measure=match flags[3] {0=>crate::Measure::ExactBrotli,_=>unreachable!()};
    let recording=recording.filter(|_|flags[4]!=0);
''')
    replace('        ColdEntries::Automatic,','        &mut census,','        cold,transport,measure,\n')
    s=s[:s.index('    let manifest = contract')]+read('agent.rs')
    (src/'agent_manifest.rs').write_text(s)
if __name__=='__main__':
    work=P(os.environ['TMPDIR'])
    install(work/'reference',P(os.environ['RUST_TREE']),work)
