"""Replace only named production bodies in a private tree. Never patch test sources."""
from collections import Counter
from pathlib import Path
import json, os, re, shutil, subprocess, sys

def install(work,root):
    tree=work/'linked'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'web/src'
    def read(name):
        return (root/'web/src'/name).read_text()
    def write(name,body):
        p=src/name
        if not p.exists() or p.read_text()!=body: p.write_text(body)
    def adapter(name):
        return (Path('oracle/adapter')/(name+'.rs')).read_text()
    def splice(s,start,end,body):
        a=s.index(start)
        return s[:a]+body+s[s.index(end,a):]
    write('lib.rs',read('lib.rs').replace('pub(crate) mod modules;', '#[path = "modules_adapter.rs"]\npub(crate) mod modules;')+'\nextern crate web_modules_adapter as kw;\n'+adapter('rows'))
    build=(root/'web/build.rs').read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("MODULES_LIB"));
    println!("cargo:rerun-if-changed={}/libweb_modules_adapter.rlib",env!("MODULES_LIB"));''')
    write('../build.rs',build)
    bundle=splice(read('world_bundle.rs'),'    let Some((site, surface))', '    let (options, scale)',adapter('select'))
    bundle=bundle.replace('use std::{collections::BTreeMap, path::Path};','use std::path::Path;')
    bundle=bundle.replace('type Files = BTreeMap<String, Vec<u8>>;','use crate::kw::files::Files;')
    bundle=bundle.replace('&mut Files,','&mut Vec<u8>,').replace('delivery: publish(app,','delivery: publish_flat(app,')
    bundle=splice(bundle,'fn options(', 'pub(super) fn publish(',adapter('options')+'\n')
    bundle=bundle.replace('messages: BTreeMap<String, serde_json::Value>,','messages: String,')
    write('world_bundle.rs',splice(bundle,'pub(super) fn publish(', '#[cfg(test)]',adapter('bundle')+'\nuse crate::kw::k;\n'+adapter('diagnostic')+'\n'))
    write('world_message.rs',adapter('message'))
    s=splice(read('world.rs'),'pub(crate) fn runtime(', '#[cfg(test)]',adapter('world')+'\n')
    s=splice(s,'    pub(crate) fn read(', '    pub(crate) fn init(',adapter('read')+'\n')
    s=s.replace('        if let Some(rows) = manifest.get("web_worlds")','        let mut selected=Vec::new();\n        if let Some(rows) = manifest.get("web_worlds")')
    s=s.replace('let selection = bundle::select(plan, name, row, app, inputs, assets, static_only)',"""
                let mut reads=Vec::new();
                let mut writes=Vec::new();
                let delivery=bundle::select(plan,name,row,app,&mut reads,&mut writes,static_only);
                crate::kw::publication::apply(inputs,&reads);
                crate::kw::publication::apply(assets,&writes);
                let selection=delivery""")
    s=splice(s,'                if !bundle.options','        census.worlds',"""                selected.push((name,bundle));
            }
        }
"""+adapter('transfer'))
    s=splice(s,'    pub(crate) fn admits(', '\n}\n\n/// Emit a combined',adapter('world_queries'))
    s=splice(s,'/// Emit a combined','fn press_cursor(',adapter('active')+'\n')
    s=splice(s,'/// Cold HTML canvas','/// Default positional value','')
    s=splice(s,'/// Default positional value','pub(crate) fn runtime(',adapter('resource')+'\n')
    s=s.replace('!self.names.is_empty()', 'crate::kw::k::web_world_enabled(self.names.len().try_into().unwrap()).unwrap()')
    write('world.rs',s.replace('ResourcesRow, TypeKind, TypesId','ResourcesRow'))
    s=splice(read('modules.rs'),'pub(crate) fn runtime(','pub(crate) fn native_view_tag',adapter('modules')+'\n')
    s=splice(s,'        let copy_text =', '        let modules = Self::read',adapter('init'))
    s=splice(s,'            let slug = pkg','            if let Some(cfg)',adapter('package'))
    s=splice(s,'    pub(crate) fn admits_view(', '    pub(crate) fn has_command(',adapter('queries'))
    s=splice(s,'    pub(crate) fn command(', '\n}\n\nfn grant_lines',adapter('commands'))
    s=splice(s,'        !self.needs_activation','\n    }',"""
        let (ids,ends)=crate::kw::table(self.loaders.keys().map(String::as_str));
        crate::kw::k::web_modules_can_share_data(self.needs_activation,&ids,&ends).unwrap()""")
    s=s.replace('self.has_operation(name) || (name == "copyText" && self.clipboard.is_some())',
        'crate::kw::k::web_modules_has_command(self.has_operation(name),self.clipboard.is_some(),name.as_bytes()).unwrap()')
    s=splice(s,'    ["index.mjs",','\n}',"""
    match crate::kw::k::web_modules_entry(dir.join("index.mjs").is_file().into(),dir.join("index.js").is_file().into()).unwrap(){
        1=>Some("index.mjs"),2=>Some("index.js"),_=>None
    }""")
    s=splice(s,'    Ok(format!(",nativeView:', '\n}',"""
    Ok(crate::kw::text("view_row",|dst|crate::kw::k::web_modules_view_row_field(1,tag.as_bytes(),props_js.as_bytes(),dst)))""")
    s=splice(s,'        // Legacy and standard providers', '        Ok(Self {\n            loaders,',"""        let (lines,line_ends)=crate::kw::table(grant_lines(manifest));
        let (ids,id_ends)=crate::kw::table(loaders.keys().map(String::as_str));
        let (allowed,allowed_ends)=crate::kw::table(local_grants.iter().map(String::as_str));
        let mut meta=[0;2];
        let grants=crate::kw::text("grants",|dst|crate::kw::k::web_modules_grants(&lines,&line_ends,&ids,&id_ends,
            &allowed,&allowed_ends,&mut meta,dst));
""")
    s=splice(s,'        let mut runtime =','        if needs_auth_callback {','''        let runtime=crate::kw::text("host",|dst|crate::kw::k::web_modules_host(local.into(),dst));
        crate::kw::publication::publish(assets,1,"",runtime.as_bytes());
''')
    s=splice(s,'            for (src, dst) in [','                let bytes = std::fs::read(auth_dir',"""
            for (index,src) in ["auth-callback.html","auth-callback.js"].into_iter().enumerate(){
""")
    s=s.replace('assets.insert(dst.into(), bytes);','crate::kw::publication::publish(assets,2+index as u8,"",&bytes);')
    s=s.replace('!self.loaders.is_empty()','crate::kw::k::web_modules_enabled(self.loaders.len().try_into().unwrap()).unwrap()')
    s=s.replace('!self.views.is_empty()','crate::kw::k::web_modules_has_views(self.views.len().try_into().unwrap()).unwrap()')
    # routes_tests.rs includes the shipping source by filename. Keep that
    # original file unchanged and redirect the linked module at its declaration.
    write('modules.rs',read('modules.rs'))
    s=s.replace('pub(crate) mod local;','#[path = "modules/local.rs"]\\npub(crate) mod local;'.replace('\\n','\n'))
    s=s.replace('mod local_tests;', '#[path = "modules/local_tests.rs"]\nmod local_tests;')
    s=s.replace('(first.op == Opcode::Str && second.op == Opcode::Return && ops.next().is_none())',
        '(crate::kw::k::web_modules_native_view_tag(true,true,true, if ops.next().is_some(){3}else{2}, first.op==Opcode::Str,second.op==Opcode::Return,1).unwrap()!=0)')
    s=splice(s,'fn bundle_app_web_dir(', '/// Emit the ',adapter('walk')+'\n')
    write('modules_adapter.rs',s)
    local=splice(read('modules/local.rs'),'    let bytes = format!','    Ok((\n        name,',adapter('local'))
    local=splice(local,'    let meta: Value =', '    for view in &schema.views',adapter('graph')+adapter('exports'))
    local=splice(local,'    if !parsed.module_record','    let fields =',"""
    let imports=parsed.module_record.requested_modules.len()+parsed.module_record.dynamic_imports.len();
    match validate(imports.try_into().unwrap()){
        -7=>return Err(format!("{file}: use static paths to bundle every imported dependency")),
        -8=>return Err(format!("{file}: __exact is reserved for generated bindings")),
        result=>assert_eq!(result,0),
    }
""")
    local=local[:local.index('    Ok(format!(',local.index('pub(crate) fn resource_row'))]+'''    Ok(crate::kw::text("local_row",|dst|crate::kw::k::web_modules_local_resource_row(
        initial.as_bytes(),gate.as_bytes(),call.as_bytes(),decode.as_bytes(),name.as_bytes(),dst)))
}
'''+adapter('handler')
    write('modules/local.rs',local.replace('use sha2::{Digest, Sha256};',''))
    s=splice(read('preview.rs').replace('use url::Url;',''),'fn url_origin(', "fn value<'a>",'')
    s=splice(s,'pub fn managed(', 'fn declared_origins(',adapter('managed')+'\n')
    s=splice(s,'fn declared_origins(', 'fn frame_origin(',adapter('policy')+'\n')
    s=s.replace('collections::{BTreeMap, BTreeSet}', 'collections::BTreeMap')
    s=s.replace('origins: BTreeSet<String>,','origins: Vec<String>, literals:u32, bound:bool,')
    s=s.replace('origins: BTreeSet::new(),','origins: Vec::new(), literals:0, bound:false,')
    s=s.replace('frames.origins.insert(origin);','frames.origins.push(origin);')
    s=s.replace('        if has_bound_src {','        frames.literals=frames.origins.len().try_into().unwrap(); frames.bound=has_bound_src; if has_bound_src {')
    s=splice(s,'fn frame_origin(', 'impl Previews {',adapter('frame')+'\n')
    write('preview.rs',s[:s.index('    pub fn document_head(')]+adapter('preview')+'}\n')
    for item in ('world.rs','modules.rs','world_bundle.rs'):
        assert read(item).split('#[cfg(test)]',1)[1]==(src/item).read_text().split('#[cfg(test)]',1)[1]
    for item in ('src/modules/local_tests.rs','tests/support/app_imports.rs','tests/products.rs','tests/pinned_modules.rs'):
        assert (root/'web'/item).read_bytes()==(tree/'web'/item).read_bytes()
    for item in ('modules_adapter.rs','modules/local.rs','world.rs','world_bundle.rs','preview.rs'):
        code=(src/item).read_text().split('#[cfg(test)]',1)[0]
        assert '::publication::' in code and not re.search(r'\b(?:assets|inputs)\s*\.\s*insert\b',code),item
    return tree

def sections(text):
    return re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text)[1:]

def totals(text):
    summary=Counter()
    for part in sections(text):
        # Nested runners may also print a libtest summary.
        matches=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part,re.M)
        if matches:
            summary.update(dict(zip(['passed','failed','ignored'],map(int,matches[-1]))))
    return dict(summary)

def diagnostics(text,key,work,root):
    detail=''.join(s for s in sections(text) if 'test result: FAILED' in s or 'error: doctest failed' in s) or text
    detail=re.sub(r'^test .* \.\.\. (ok|ignored.*)\n','',detail,flags=re.M)
    detail=detail.replace(str(work),'$TMPDIR').replace(str(root),'$RUST_TREE')
    detail=detail.replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    if os.environ.get('LANE_ROOT'):
        detail=detail.replace(os.environ['LANE_ROOT'],'$LANE_ROOT')
    detail=detail.replace(str(Path.home()),'$HOME')
    path=Path('oracle')/(key+'-failures.txt')
    path.write_text('\n'.join(l.rstrip() for l in detail.splitlines()).rstrip()+'\n')
    return str(path)

def stock_tree(work,root):
    # Two route tests use the workspace-relative target directory even when
    # CARGO_TARGET_DIR is elsewhere. Keep their output out of the reference.
    stock=work/'stock-tree'
    if not stock.exists():
        shutil.copytree(root,stock,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (stock/'target').mkdir(exist_ok=True)
    return stock

def integrate(work,full):
    root=Path(os.environ['RUST_TREE'])
    tree=install(work,root)
    (tree/'target').mkdir(exist_ok=True)
    from guards import instrument, guard
    from gate import outcome, accept
    env=dict(os.environ,MODULES_LIB=str(work),BINDINGS=str(instrument(work)),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    cmd=['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_modules_adapter',
         '-L','native='+str(work),'-l','static=webmodules','oracle/adapter/lib.rs','-o',str(work/'libweb_modules_adapter.rlib')]
    subprocess.run(cmd,check=True,env=env)
    report={'compiler_pin':env['K_PIN'],'rust_pin':env['EXACT3_PIN'],'full':full,
            'adapter':' '.join(cmd).replace(str(work),'$TMPDIR'),'targets':{}}
    suites=[('stock',root,'exact-static-web'),('stock-dependent',root,'exact-web-routes-check'),('linked',tree,'exact-static-web'),('dependent',tree,'exact-web-routes-check')]
    if '--linked' in sys.argv:
        previous=json.loads(Path('integration.json').read_text())
        assert previous['rust_pin']==report['rust_pin']
        for key in ('stock','stock-dependent'):
            report['targets'][key]=previous['targets'][key]
        suites=suites[2:]
    for key,base,package in suites:
        if key in ('stock','stock-dependent'): base=stock_tree(work,root)
        trace=work/(key+'.tsv')
        trace.write_text('')
        env['MODULES_TRACE']=str(trace)
        if base==tree: env['CARGO_TARGET_DIR']=str(work/'linked-target')
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(base/'Cargo.toml'),'-p',package]
        if not full and package=='exact-static-web':
            cmd+=['--lib','--test','pinned_modules','--test','products','--test','static_data_pages']
        print(key,cmd,flush=True)
        log=work/(key+'.log')
        with log.open('w') as output:
            status=subprocess.run(cmd,env=env,stdout=output,stderr=subprocess.STDOUT).returncode
        text=log.read_text()
        summary=totals(text)
        calls=Counter()
        tests=set()
        with trace.open() as entries:
            for row in entries:
                thread,entry=row.rstrip('\n').split('\t')
                tests.add(thread)
                calls[entry]+=1
        tests=sorted(tests)
        result=dict(target_dir='$TMPDIR/linked-target' if base==tree else '$CARGO_TARGET_DIR',command=' '.join(cmd).replace(str(work),'$TMPDIR').replace(str(root),'$RUST_TREE'),
                    exit=status,run=outcome(text,status),counts=dict(summary),calls=dict(calls),test_threads=tests)
        if key=='linked':
            result['skip']=guard(work,text,env,trace)
            if result['skip']['survived'] or not result['skip']['refused']: result['exit']=status or 1
        if status:
            result['diagnostics']=diagnostics(text,key,work,root)
        report['targets'][key]=result
        print(key,status,summary,calls,flush=True)
        Path('integration.json').write_text(json.dumps(report,indent=2)+'\n')
        if not summary or (key=='linked' and not calls):
            raise RuntimeError(f'{key} did not reach its test or adapter entry points')
    report['matched']=accept(report)
    Path('integration.json').write_text(json.dumps(report,indent=2)+'\n')
    return report

if __name__=='__main__':
    result=integrate(Path(os.environ['TMPDIR']), '--full' in sys.argv)
    sys.exit(int(not result['matched']))
