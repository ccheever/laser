"""Keep the dependency-facing Rust parts visible in the disposable tree.

The line intervals are inclusive at the Exact3 pin. They retain the
original test modules, type declarations and outstanding Rust host work.
"""
from pathlib import Path
import re, shutil
from integration import root, work, src, tree, source

def part(name):
    return Path('oracle/adapter',name+'.rs').read_text()

def lines(name):
    rows=source(name).splitlines(keepends=True)
    return lambda a,b=None: ''.join(rows[a-1:b])

def head():
    s=lines('head')
    # Plan walk, route address service, boot and typed JSON transport.
    host=part('query')+s(84,118)+s(193,310)
    host=host.replace('format!("head/{}.html", documents.len())',
        'text(|d| k::web_pages_file(documents.len() as u64,d))')
    host=host.replace('if !enabled(plan) {\n        return Ok(());\n    }\n    known.check(known.concrete)?;', '''
    match k::web_pages_populate(enabled(plan),known.state[0],known.state[1]).unwrap(){
        0=>return Ok(()), -1=>return Err(known.overflow()),1=>(),_=>unreachable!(),
    }''')
    host=host.replace("let target = raw.split('#').next().unwrap();",'''let n=k::web_pages_cold(raw.as_bytes()).unwrap();
                let target=&raw[..usize::try_from(n).unwrap()];''').replace('if target.starts_with(\'/\') && !target.starts_with("//")','if n>0')
    host=host.replace('let mut targets = std::collections::BTreeSet::new();','let mut targets = Vec::new();').replace('targets.insert(', 'targets.push(')
    host=host.replace('for url in targets {','''let (data,offsets)=pack(targets.iter().map(String::as_str));
        let mut ids=vec![0;targets.len()];
        let mut temp=ids.clone();
        let n=k::web_pages_enumerate(&data,&offsets,&mut ids,&mut temp).unwrap();
        for &id in &ids[..usize::try_from(n).unwrap()] {
            let url=std::mem::take(&mut targets[id as usize]);''')
    host=host.replace("path_heads&&!url.contains('?')",'k::web_pages_path_head(false,false,!path_heads,url.as_bytes()).unwrap()')
    host=host.replace('if !files.contains_key("routes.json") {','if k::web_pages_statuses(files.contains_key("routes.json"),false,false,0).unwrap()== -2 {')
    host=host.replace(s(296,301),'''                    let status=row["document"].as_str().and_then(|f| statuses.get(f)).copied();
                    let n=k::web_pages_statuses(true,row.get("redirect").is_some(),status.is_some(),u32::from(status.unwrap_or(0))).unwrap();
                    if n>=0 {row["status"]=serde_json::json!(n);}
''')
    host=host.replace('serde_json::json!({"url":url,"document":file,"head_path":false})',
        'crate::pages_bridge::row(2,url,&file,false)')
    host=host.replace('serde_json::json!({"url":url,"document":file,"head_path":k::web_pages_path_head(false,false,!path_heads,url.as_bytes()).unwrap()})',
        'crate::pages_bridge::row(3,&url,&file,path_heads)')
    return part('head')+'\n'+host+s(311)

def native():
    s=lines('native_route')
    types=s(1,126).replace('matches!(self, Self::Static)','k::web_pages_is_static(tag(Some(self))).unwrap()')
    # Dependency services: source map, ordered opcode reads, engine
    # visibility and evaluation. Original proof scheduling remains explicit.
    visible=s(427,451)
    visible=visible[:visible.index('            let in_list =')]+'''
            let key=list.as_deref().is_some_and(|k|node.props.str(PropId::NavigationKey)==Some(k));
            let width=key && runner.view_site(id).is_some_and(|site|crate::routes::split::width(plan,site.0 as usize).is_some());
            let state=k::web_pages_visible(in_list,key,width,runner.inactive(id)).unwrap();
            if state==0 {continue;}
            let in_list=state==2;
'''+visible[visible.index('            pending.extend'):]
    prove=s(538,569)+"""
    if let Some(reason)=first_persisted_input(plan,&persisted){return Proof::Refused(reason);}
"""+s(598,611)+"""
    if let Some(reason)=pending_request(plan,runner){return Proof::Refused(reason);}
"""+s(623,652)+'''
        for handler in row.handlers.iter().map(|h|plan.handler(h)) {
            let navigate=handler.event==EventKind::Navigate;
            let nav=!navigate && crate::snapshot::navigation(plan,site,node.props.str(PropId::Href).is_some());
            match k::web_pages_handler(navigate,nav).unwrap(){
                1=>{owners.insert(site.0);},
                2=>return Proof::Refused(Reason::Handler{location:node_location(site,map,app),
                    action:authored_name(plan.str(plan.action(handler.action).name))}),
                0=>(),_=>unreachable!(),
            }
        }
        if let Some(raw)=node.props.str(PropId::Href){
            let end=k::web_pages_cold(raw.as_bytes()).unwrap();
            if end>0 {targets.insert(raw[..end as usize].to_string());}
        }
    }
'''+s(674,700)+s(708,731)+'''
            let failed=eval_run(&steps,plan,&mut probe).is_err();
            let changed:Vec<_>=initial_slots.iter().enumerate().map(|(i,v)|u8::from(probe.slots.get(i)!=Some(v))).collect();
            let router=plan.router.map_or(u32::MAX,|id|id.0);
            let r=k::web_pages_probe(failed,probe.sent,probe.commanded,&changed,router).unwrap();
            let target=target.clone();
            return Proof::Refused(match r {
                0=>continue,
                -1=>Reason::LinkFailed{target},
                -2=>Reason::LinkEffect{target,effect:LinkEffect::Request},
                -3=>Reason::LinkEffect{target,effect:LinkEffect::Command},
                id=>Reason::LinkSlotWrite{target,slot:authored_name(plan.str(plan.slots[id as usize-1].name))},
            });
'''+s(758,762)
    return types+part('native_route')+'\n'+s(174,193)+s(227,259)+visible+s(472,537)+prove+s(825)

def install(run):
    bindings=(work/'pages.rs').read_text()
    # Only a successful ABI return is a hit. Record each entry at most
    # once per test thread, keeping trace IO independent of loop length.
    def hit(m):
        return m[0]+' crate::hit("'+m[1]+'");'
    bindings=re.sub(r'(?ms)^pub fn (web_\w+)\(.*?LaserError::from_status\(st\)\?;',hit,bindings)
    assert bindings.count('crate::hit(')==bindings.count('pub fn web_')
    def control(m):
        return m[0]+'\n    if crate::skip("'+m[1]+'") {return Ok(Default::default());}'
    bindings=re.sub(r'(?m)^pub fn (web_\w+)\([^\n]+\{',control,bindings)
    assert bindings.count('crate::skip(')==bindings.count('pub fn web_')
    abi=work/'web_pages_k.rs'
    abi.write_text(bindings+'''
pub mod records { include!("pagesrecords.rs"); }
pub mod route { include!("pagesroute.rs"); }
pub mod inputs { include!("pagesinputs.rs"); }
thread_local! {static SEEN:std::cell::RefCell<std::collections::BTreeSet<&'static str>>=Default::default();}
fn skip(name:&str)->bool {
    static FAULT:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    let fault=FAULT.get_or_init(||std::env::var("PAGES_BYPASS").ok());
    if fault.as_deref()==Some(name) { eprintln!("seeded bypass {name}"); true } else { false }
}
fn hit(name:&'static str) {
    use std::io::Write;
    if !SEEN.with(|s|s.borrow_mut().insert(name)){return}
    let Some(path)=std::env::var_os("PAGES_HITS") else {return};
    let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
    let t=std::thread::current();
    file.write_all(format!("{}\\t{name}\\n",t.name().unwrap_or("worker")).as_bytes()).unwrap();
}
''')
    # Cargo must track the bindings and all four archives. A search
    # path alone let another scratch checkout resolve an old rlib.
    package=tree/'web/pages-k'
    package.mkdir(exist_ok=True)
    (package/'Cargo.toml').write_text('''[package]
name="web-pages-k"
version="0.0.0"
edition="2021"
[lib]
path="web_pages_k.rs"
''')
    for name in ['web_pages_k.rs','pagesrecords.rs','pagesroute.rs','libpagesinputs.a','libpages.a','libpagesroute.a','libpagesrecords.a']:
        shutil.copyfile(work/name,package/name)
    reader=(work/'pagesinputs.rs').read_text()
    reader=re.sub(r'(?ms)^pub fn (web_url_inputs_read)\(.*?LaserError::from_status\(st\)\?;',hit,reader)
    assert reader.count('crate::hit(')==1
    (package/'pagesinputs.rs').write_text(reader)
    (package/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    for name in ["pages","pagesroute","pagesrecords","pagesinputs"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed=lib{name}.a");
    }
}
''')
    manifest=(root/'web/Cargo.toml').read_text()
    (tree/'web/Cargo.toml').write_text(manifest.replace('[dependencies]','[dependencies]\nweb-pages-k = { path = "pages-k" }'))
    lock=(root/'Cargo.lock').read_text()
    pos=lock.index('dependencies = [',lock.index('name = "exact-static-web"'))+len('dependencies = [')
    (tree/'Cargo.lock').write_text(lock[:pos]+'\n "web-pages-k",'+lock[pos:]+'\n[[package]]\nname = "web-pages-k"\nversion = "0.0.0"\n')
    shutil.copyfile(root/'web/build.rs',tree/'web/build.rs')
    (src/'lib.rs').write_text(source('lib')+'\nextern crate web_pages_k;\nmod pages_bridge;\n#[allow(dead_code, unused_imports)] mod pages_inputs;\n#[allow(dead_code,unused_imports)] mod pages_records;\n')
    records=Path('../records/oracle/adapter')
    code=(records/'diagnostic.rs').read_text()+(records/'carrier.rs').read_text()
    (src/'pages_records.rs').write_text(code.replace('web_records_k::ffi','web_pages_k::records::ffi'))
    (src/'pages_bridge.rs').write_text(part('pages_bridge'))
    (src/'static_pages.rs').write_text(part('static_pages'))
    # Use only the sibling reader interface needed by pages. Keep the
    # reference capture on the original Rust URL analyzer.
    sibling=Path('../routespec/oracle/adapter')
    url=(sibling/'url.rs').read_text().split('pub(crate) fn needed')[0]
    packet='\n'.join((sibling/f).read_text() for f in ['rows.rs','inputs.rs'])
    (src/'pages_inputs.rs').write_text('use web_pages_k::inputs as k;\n'+packet+'\n'+url)
    for name,body in [('head',head()),('native_route',native())]:
        (src/(name+'.rs')).write_text(body.replace('crate::url_inputs::','crate::pages_inputs::'))
    for name,start in [('native_route',825),('head',311)]:
        assert (src/(name+'.rs')).read_text().endswith(lines(name)(start))
    for test in (root/'web/tests').glob('*.rs'):
        assert test.read_bytes()==(tree/'web/tests'/test.name).read_bytes()
