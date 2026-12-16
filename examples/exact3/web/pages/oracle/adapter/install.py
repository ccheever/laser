"""Keep the dependency-facing Rust parts visible in the disposable tree.

The line intervals are inclusive at the Exact3 pin. They retain the
original test modules, type declarations and outstanding Rust host work.
"""
from pathlib import Path
from hashlib import sha256
import re, shutil
from integration import root, work, src, tree, source

def part(name):
    return Path('oracle/adapter',name+'.rs').read_text()

def lines(name):
    rows=source(name).splitlines(keepends=True)
    return lambda a,b=None: ''.join(rows[a-1:b])

def head():
    s=lines('head')
    return part('head')+'\n'+part('query')+s(84,118)+part('documents')+s(311)

def reason_types(original):
    # Preserve Rust input types, remove every field attribute and derive
    # used by the original serializer. Oracle and adapter use the same cut.
    body=re.sub(r'(?m)^[ \t]*#\[serde\(.*\n','',original.replace(', Serialize)',')'))
    return body.rstrip()[:-1]+'    Settled { code:u32 },\n}\n'+part('reason')

def native():
    s=lines('native_route')
    types=s(1,126).replace('matches!(self, Self::Static)','k::web_pages_is_static(tag(Some(self))).unwrap()')
    prefix=types[:types.index('#[derive(Clone, Debug, PartialEq, Eq, Serialize)]')]
    end=types.index('/// What region splitting')
    types=prefix+reason_types(types[len(prefix):end])+types[end:types.index('pub(crate) struct RouteRecord')]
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
    let mut owners=vec![0u8;plan.nodes.len()];
    let mut targets=Vec::<String>::new();
"""+s(624,652)+'''
        for handler in row.handlers.iter().map(|h|plan.handler(h)) {
            let navigate=handler.event==EventKind::Navigate;
            let nav=!navigate && crate::snapshot::navigation(plan,site,node.props.str(PropId::Href).is_some());
            match k::web_pages_handler(navigate,nav).unwrap(){
                1=>{owners[site.0 as usize]=1;},
                2=>return Proof::Refused(Reason::Handler{location:node_location(site,map,app),
                    action:authored_name(plan.str(plan.action(handler.action).name))}),
                0=>(),_=>unreachable!(),
            }
        }
        if let Some(raw)=node.props.str(PropId::Href){
            let end=k::web_pages_cold(raw.as_bytes()).unwrap();
            if end>0 {targets.push(raw[..end as usize].to_string());}
        }
    }
'''+s(674,700)+"{"+part('probe')+"}\n}\n"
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
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    for name in ["pages","pagesroute","pagesrecords","pagesinputs"] {
        println!("cargo:rustc-link-lib=static={name}");
        println!("cargo:rerun-if-changed=lib{name}.a");
    }
}
''')
    # Cargo can reuse a build script from another scratch tree sharing
    # this target directory. Key the bridge by its actual native inputs.
    digest=sha256(str(package).encode())
    for archive in sorted(package.glob('*.a')):
        digest.update(archive.read_bytes())
    version='0.0.0-'+digest.hexdigest()[:16]+'k'
    spec=package/'Cargo.toml'
    spec.write_text(spec.read_text().replace('0.0.0',version))
    manifest=(root/'web/Cargo.toml').read_text()
    (tree/'web/Cargo.toml').write_text(manifest.replace('[dependencies]','[dependencies]\nweb-pages-k = { path = "pages-k" }'))
    lock=(root/'Cargo.lock').read_text()
    pos=lock.index('dependencies = [',lock.index('name = "exact-static-web"'))+len('dependencies = [')
    (tree/'Cargo.lock').write_text(lock[:pos]+'\n "web-pages-k",'+lock[pos:]+'\n[[package]]\nname = "web-pages-k"\nversion = "'+version+'"\n')
    shutil.copyfile(root/'web/build.rs',tree/'web/build.rs')
    (src/'lib.rs').write_text(source('lib')+'\nextern crate web_pages_k;\nmod pages_bridge;\n#[allow(dead_code, unused_imports)] mod pages_inputs;\n#[allow(dead_code,unused_imports)] mod pages_records;\n')
    records=Path('../records/oracle/adapter')
    code=(records/'diagnostic.rs').read_text()+(records/'carrier.rs').read_text()
    (src/'pages_records.rs').write_text(code.replace('web_records_k::ffi','web_pages_k::records::ffi'))
    # Match each helper result against the instrumented stock build.
    # The linked code sees no answers. Only the observer writes a trace.
    observer=Path('oracle/observe.rs').read_text().replace('PAGES_CAPTURE','PAGES_HELPERS')
    (src/'pages_bridge.rs').write_text(part('pages_bridge')+'\n'+observer)
    shutil.copyfile('../shared/adapter/file_map.rs',src/'pages_files.rs')
    with (src/'lib.rs').open('a') as f:
        f.write('mod pages_files;\n')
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
