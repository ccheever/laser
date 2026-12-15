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
    write('world_message.rs',adapter('message'))
    s=splice(read('world.rs'),'pub(crate) fn runtime(', '#[cfg(test)]',adapter('world')+'\n')
    s=splice(s,'/// Cold HTML canvas','/// Live view children','')
    s=splice(s,'/// Default positional value','pub(crate) fn runtime(',adapter('resource')+'\n')
    s=s.replace('!self.names.is_empty()', 'crate::kw::k::web_world_enabled(self.names.len().try_into().unwrap()).unwrap()')
    write('world.rs',s.replace('ResourcesRow, TypeKind, TypesId','ResourcesRow'))
    s=splice(read('modules.rs'),'pub(crate) fn runtime(','pub(crate) fn native_view_tag',adapter('modules')+'\n')
    s=splice(s,'        let mut runtime =','        if needs_auth_callback {','''        let runtime=crate::kw::text("host",|dst|crate::kw::k::web_modules_host(local.into(),dst));
        assets.insert("exact-modules.mjs".into(),runtime.into_bytes());
''')
    s=s.replace('!self.loaders.is_empty()','crate::kw::k::web_modules_enabled(self.loaders.len().try_into().unwrap()).unwrap()')
    s=s.replace('!self.views.is_empty()','crate::kw::k::web_modules_has_views(self.views.len().try_into().unwrap()).unwrap()')
    # routes_tests.rs includes the shipping source by filename. Keep that
    # original file unchanged and redirect the linked module at its declaration.
    write('modules.rs',read('modules.rs'))
    s=s.replace('pub(crate) mod local;','#[path = "modules/local.rs"]\\npub(crate) mod local;'.replace('\\n','\n'))
    s=s.replace('mod local_tests;', '#[path = "modules/local_tests.rs"]\nmod local_tests;')
    write('modules_adapter.rs',s)
    local=splice(read('modules/local.rs'),'    let bytes = format!','    Ok((\n        name,',adapter('local'))
    local=local[:local.index('    Ok(format!(',local.index('pub(crate) fn resource_row'))]+'''    Ok(crate::kw::text("local_row",|dst|crate::kw::k::web_modules_local_resource_row(
        initial.as_bytes(),gate.as_bytes(),call.as_bytes(),decode.as_bytes(),name.as_bytes(),dst)))
}
'''+adapter('handler')
    write('modules/local.rs',local.replace('use sha2::{Digest, Sha256};',''))
    s=read('preview.rs')
    write('preview.rs',s[:s.index('    pub fn document_head(')]+adapter('preview')+'}\n')
    for item in ('world.rs','modules.rs'):
        assert read(item).split('#[cfg(test)]',1)[1]==(src/item).read_text().split('#[cfg(test)]',1)[1]
    for item in ('src/modules/local_tests.rs','tests/support/app_imports.rs','tests/products.rs','tests/pinned_modules.rs'):
        assert (root/'web'/item).read_bytes()==(tree/'web'/item).read_bytes()
    return tree

def integrate(work,full):
    root=Path(os.environ['RUST_TREE'])
    tree=install(work,root)
    env=dict(os.environ,MODULES_LIB=str(work),BINDINGS=str(work/'webmodules.rs'),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    cmd=['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','web_modules_adapter',
         '-L','native='+str(work),'-l','static=webmodules','oracle/adapter/lib.rs','-o',str(work/'libweb_modules_adapter.rlib')]
    subprocess.run(cmd,check=True,env=env)
    report={'compiler_pin':env['K_PIN'],'rust_pin':env['EXACT3_PIN'],'full':full,
            'adapter':' '.join(cmd).replace(str(work),'$TMPDIR'),'targets':{}}
    suites=[('stock',root,'exact-static-web'),('linked',tree,'exact-static-web'),('dependent',tree,'exact-web-routes-check')]
    if '--linked' in sys.argv:
        report['targets']['stock']=json.loads(Path('integration.json').read_text())['targets']['stock']
        suites=suites[1:]
    for key,base,package in suites:
        trace=work/(key+'.tsv')
        trace.write_text('')
        env['MODULES_TRACE']=str(trace)
        if base==tree: env['CARGO_TARGET_DIR']=str(work/'linked-target')
        cmd=['cargo','test','--offline','--locked','--no-fail-fast','--manifest-path',str(base/'Cargo.toml'),'-p',package]
        if (not full or key=='stock') and package=='exact-static-web':
            cmd+=['--lib','--test','pinned_modules','--test','products','--test','static_data_pages']
        print(key,cmd,flush=True)
        log=work/(key+'.log')
        with log.open('w') as output:
            status=subprocess.run(cmd,env=env,stdout=output,stderr=subprocess.STDOUT).returncode
        text=log.read_text()
        summary=Counter()
        for match in re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text,re.M):
            summary.update(dict(zip(['passed','failed','ignored'],map(int,match))))
        calls=Counter(line.split('\t')[-1] for line in trace.read_text().splitlines())
        tests=sorted(set(line.split('\t')[0] for line in trace.read_text().splitlines()))
        result=dict(target_dir='$TMPDIR/linked-target' if base==tree else '$CARGO_TARGET_DIR',command=' '.join(cmd).replace(str(work),'$TMPDIR').replace(str(root),'$RUST_TREE'),
                    exit=status,counts=dict(summary),calls=dict(calls),test_threads=tests)
        if status:
            parts=re.split(r'(?=^ +Running .+\.rs \()',text,flags=re.M)
            detail=''.join(s for s in parts if 'test result: FAILED' in s or 'error[' in s) or text
            detail=re.sub(r'^test .* \.\.\. (ok|ignored.*)\n','',detail,flags=re.M)
            detail=detail.replace(str(work),'$TMPDIR').replace(str(root),'$RUST_TREE').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
            path=Path('oracle')/(key+'-failures.txt')
            path.write_text('\n'.join(l.rstrip() for l in detail.splitlines())+'\n')
            result['diagnostics']=str(path)
        report['targets'][key]=result
        print(key,status,summary,calls,flush=True)
        Path('integration.json').write_text(json.dumps(report,indent=2)+'\n')
        if key=='linked' and not summary: break
    return report

if __name__=='__main__':
    result=integrate(Path(os.environ['TMPDIR']), '--full' in sys.argv)
    sys.exit(int(any(target['exit'] for target in result['targets'].values())))
