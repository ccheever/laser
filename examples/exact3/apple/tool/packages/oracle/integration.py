import os, re, shutil, subprocess, sys
from pathlib import Path
work=Path(os.environ['TMPDIR']).resolve()
tree=work/'tree'
tool=tree/'apple/tool'
src=tool/'src/build/native_views'
adapter=Path('oracle/adapter')
reference=Path(os.environ['RUST_TREE']).resolve()
cargo=['cargo','test','--offline','--locked','-p']
os.environ['AT_VECTORS']=str(work/'vectors.tsv')
os.environ['AT_WORK']=str(work)

def prepare():
    if not tree.exists():
        shutil.copytree(reference,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        subprocess.run(['git','init','-q'],cwd=tree,check=True)
    original=reference/'apple/tool/src/build/native_views'
    for f in [*original.glob('*.rs'),original.with_suffix('.rs')]:
        shutil.copyfile(f,src.parent/f.relative_to(original.parent))
    shutil.copyfile(reference/'apple/tool/src/ledger.rs',tool/'src/ledger.rs')
    (tool/'build.rs').unlink(missing_ok=True)
    shutil.copyfile(adapter/'frames.rs',src/'frames.rs')
    shutil.copyfile(adapter/'schema.rs',src/'schema.rs')
    append(src.with_suffix('.rs'),'mod bridge; mod schema;\n')
    import fixture_plans
    fixture_plans.install(sys.modules[__name__])

def append(path,code):
    with path.open('a') as f: f.write('\n'+code+'\n')

def attachment(txt):
    a=txt.index('            registry.push_str("@MainActor ");')
    b=txt.index('\n        }',a)
    c=txt.index('            registry =\n',b)
    d=txt.index('\n        }',c)
    return a,b,c,d

def collect():
    prepare()
    (src/'bridge.rs').write_text('include!("frames.rs");\n')
    append(src/'routes.rs','pub(super) fn oracle_mapper(r:&BTreeMap<String,String>,c:&BTreeSet<String>,m:bool)->String{mapper(r,c,m)}')
    append(src.with_suffix('.rs'),'#[cfg(test)] mod probe;')
    append(src/'frameworks.rs','#[cfg(test)] pub(super) fn oracle_version(s:&str)->Result<[u32;3],String>{version(s)}')
    append(src/'local.rs',Path('oracle/flags.rs').read_text())
    append(src/'reuse.rs',Path('oracle/host.rs').read_text())
    shutil.copyfile('oracle/extra.rs',src/'extra.rs')
    shutil.copyfile('oracle/directory.rs',src/'directory_vectors.rs')
    shutil.copyfile('oracle/probe.rs',src/'probe.rs')
    f=src/'local.rs'
    txt=f.read_text()
    a,b,c,d=attachment(txt)
    append(f,Path('oracle/attach.rs').read_text().replace('VIEW_BODY',txt[a:b]).replace('HOST_BODY',txt[c:d]))
    a=txt.index('    fn compile(')
    b=txt.index('        run_swift(&command',a)
    body=txt[a:b].replace('fn compile(', 'pub(super) fn oracle_compile(').replace('Result<(), String>', 'Vec<String>')
    append(f,"impl Build<'_> {\n"+body+'        command\n    }\n}')
    f=src/'frameworks.rs'
    txt=f.read_text()
    a=txt.index('        if !path.extension()',txt.index('pub fn sign_frameworks'))
    b=txt.index('        run("/usr/bin/codesign"',a)
    append(f,'pub(super) fn oracle_sign(path:&Path,identity:&str,hardened:bool)->Result<Vec<String>,String>{\n'+txt[a:b]+'Ok(args)\n}')
    shutil.copyfile('oracle/compiler.rs',src/'compiler_vectors.rs')
    f=src/'local.rs'
    txt=f.read_text()
    a=txt.index('        let grants = access')
    b=txt.index('        let mut bindings = codegen',a)
    c=txt.index('        bindings.push_str',b)
    d=txt.index('        for view in plan.views',c)
    e=txt.index('        for name in schema',d)
    g=txt.index('        result.graph.select',e)
    body=txt[a:b]+"let mut bindings=String::new();\n"+txt[c:d]+txt[e:g]
    append(f,Path('oracle/provider.rs').read_text().replace('ORACLE_BODY',body))
    f=src/'sdk.rs'
    txt=f.read_text()
    a=txt.index('        let mut roots = ')
    b=txt.index('        for source in self.bundles',a)
    append(f,'impl Graph {fn oracle_link(&self,args:&mut Vec<String>){\n'+txt[a:b]+'}}\n')
    append(f,Path("oracle/graph.rs").read_text())
    a=txt.index('            dependencies.push(')
    b=txt.index('\n        }',a)
    c=txt.index('        let os = ctx',b)
    d=txt.index('        for (path, bytes)',c)
    body=txt[c:d].replace("ctx\n            .triple","triple")
    append(f,Path('oracle/manifest.rs').read_text().replace('DEPENDENCY_BODY',txt[a:b]).replace('MANIFEST_BODY',body))
    v=work/'vectors.tsv'
    v.unlink(missing_ok=True)
    import fixture_plans
    fixture_plans.begin(sys.modules[__name__])
    command=cargo+['exact-apple-tool','--lib','--','native_views::probe::harvest_packages','native_views::fixture_plans::compare_fixture_plans','--test-threads=1']
    result=launch(command,'harvest')
    os.environ.pop('AT_PLAN_REFERENCE')
    if result['passed']!=2 or result['exit']: raise RuntimeError('oracle failed')
    return result

def launch(command,name):
    log=work/(name+'.log')
    env=os.environ.copy()
    if os.environ.get('LANE_ROOT'):
        env['TMPDIR']=str(Path(os.environ['LANE_ROOT'])/'scratch')
    home=work/'home'
    home.mkdir(exist_ok=True)
    env.setdefault('CARGO_HOME',str(Path.home()/'.cargo'))
    env.setdefault('RUSTUP_HOME',str(Path.home()/'.rustup'))
    env.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/'clang'),SWIFT_MODULECACHE_PATH=str(home/'swift'))
    with log.open('w') as out:
        r=subprocess.run(command,cwd=tree,env=env,stdout=out,stderr=subprocess.STDOUT)
    text=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    # Some library tests launch their own cargo test. Their results
    # already belong to the outer binary's pass/fail decision.
    if '--lib' in command or '--test' in command: counts=counts[-1:]
    totals=dict(command=' '.join(command),exit=r.returncode,
                **dict(zip(['passed','failed','ignored'],[sum(map(int,col)) for col in zip(*counts)] if counts else [0]*3)))
    minimum={'library':11,'native_swift':5,'views':2,'links':1,'dependent':1}.get(name,1)
    if r.returncode or not counts or totals['passed']<minimum:
        totals['output']=text.replace(str(work),'$WORK').replace(str(work.parent),'$TARGET')[-3000:]
        totals['exit']=r.returncode or 1
    print(totals,flush=True)
    return totals

def install():
    prepare()
    for f in ['bridge.rs','build.rs']:
        shutil.copyfile(adapter/f,(tool if f=='build.rs' else src)/f)
    shutil.copyfile(work/'abi/packages.rs',src/'packages.rs')
    ledger=tool/'src/ledger.rs'
    original=ledger.read_text()
    a=original.index('pub fn live_symbols(')
    b=original.index('pub fn product_link_map(',a)
    ledger.write_text(original[:a]+(adapter/'live.rs').read_text()+original[b:])
    shutil.copyfile('oracle/package_fixtures.rs',src/'package_fixtures.rs')
    append(src.with_suffix('.rs'),'#[cfg(test)] mod package_fixtures;')
    routes=src/'routes.rs'
    routes.write_text((adapter/'routes.rs').read_text()+'\n'+'#[cfg(all(test'+routes.read_text().split('#[cfg(all(test',1)[1])
    calls=src/'calls.rs'
    shutil.copyfile(adapter/'views.rs',src/'views.rs')
    original=calls.read_text()
    original=original[:original.index('fn record(')]+(adapter/'calls.rs').read_text()+original[original.index('pub(super) const HOST'):]
    calls.write_text(original.split('pub(super) fn registry')[0]+(adapter/'registry.rs').read_text()
                     +original[original.index('pub const VIEW_ONLY_ACK'):original.index('pub(crate) fn pump')]
                     +(adapter/'pump.rs').read_text())

    append(src/'bridge.rs',(adapter/'directory.rs').read_text())
    f=src/'sdk.rs'
    txt=f.read_text()
    f.write_text(txt[:txt.index("pub(super) fn entries")]+(adapter/'entries.rs').read_text()+txt[txt.index('\nfn unique'):])
    f=src.with_suffix('.rs')
    txt=f.read_text()
    txt=txt[:txt.index('pub fn discover_swift_sources')]+(adapter/'discover.rs').read_text()+txt[txt.index('/// Discover and validate'):]
    a=txt.index('    let packages = local::resolve(plan, app_dir')
    b=txt.index('\n}',a)
    f.write_text(txt[:a]+(adapter/'select.rs').read_text()+txt[b:])
    for file,name in [('frameworks','version'),('local','local')]:
        f=src/(file+'.rs')
        txt=f.read_text()
        for piece in (adapter/(name+'.rs')).read_text().rstrip().split('\n\n'):
            head=piece.split('(')[0]+'('
            a=txt.index(head)
            indent=head[:len(head)-len(head.lstrip())]
            b=txt.index('\n'+indent+'}',a)+len(indent)+2
            txt=txt[:a]+piece+txt[b:]
        f.write_text(txt)

    append(src/'bridge.rs',(adapter/'interfaces.rs').read_text())
    f=src/'reuse.rs'
    txt=f.read_text()
    a=txt.index('    fs::create_dir_all(&api)')
    b=txt.index('    let mut command = Vec::new();',a)
    txt=txt[:a]+'    super::bridge::interfaces(out,&api)?;\n'+txt[b:]
    txt=txt.replace('    let dir = out.join("HostSDK").join(name);', (adapter/'sdk_directory.rs').read_text())
    txt=txt.replace('    let mut command = Vec::new();\n','',1)
    a=txt.index('    let flags = [')
    b=txt.index('/// Give each',a)
    txt=txt[:a]+'    Ok(driver(out,0,&help,&[]))\n}\n'+(adapter/'driver.rs').read_text()+txt[b:]
    txt=txt.replace('    let mut command = args.to_vec();\n','',1)
    a=txt.index('    if help.contains(')
    b=txt.index('    run("xcrun", &command)',a)
    txt=txt[:a]+'    let command=driver(out,1,&help,args);\n'+txt[b:]
    a=txt.index('    let mut command = Vec::new();',txt.index('fn host_command'))
    b=txt.index('    if !command.iter()',a)
    b=txt.index('        command.extend(cache_flags(out)?);',b)
    txt=txt[:a]+(adapter/'reuse.rs').read_text()+txt[b:]
    txt=txt.replace('out.join("Clock.o")','artifact(out,0)').replace('out.join("HostAPI")','artifact(out,1)')
    txt=txt.replace('strings(&["swiftc", "-help-hidden"])','probe(0,"")',1)
    txt=txt.replace('strings(&["clang", "-cc1", "--help"])','probe(1,"")')
    txt=txt.replace('host.extend(["-I".into(), dir.display().to_string()]);','host.extend(probe(2,&dir.display().to_string()));')
    f.write_text(txt)

    f=src/'frameworks.rs'
    txt=f.read_text()
    a=txt.index('        if !path.extension()',txt.index('pub fn sign_frameworks'))
    b=txt.index('        run("/usr/bin/codesign"',a)
    txt=txt[:a]+(adapter/'sign.rs').read_text()+txt[b:]
    a=txt.index('        if matches!(')
    b=txt.index('            return Err',a)
    txt=txt[:a]+'        if super::bridge::ffi::at_packages_nested(path.extension().unwrap_or_default().as_encoded_bytes()).unwrap() {\n'+txt[b:]
    a=txt.index('        if name.is_empty()')
    b=txt.index('            return Err',a)
    f.write_text(txt[:a]+'        if !super::bridge::ffi::at_packages_framework_name(name.as_bytes()).unwrap() {\n'+txt[b:])
    f=src/'sdk.rs'
    txt=f.read_text()
    a=txt.index('                || !name')
    b=txt.index('            {',a)
    f.write_text(txt[:a]+'                || !super::bridge::ffi::at_packages_framework_name(name.as_bytes()).unwrap()\n'+txt[b:])

    f=src/'local.rs'
    txt=f.read_text()
    a=txt.index('        let mut command = strings(',txt.index('fn compile('))
    b=txt.index('        run_swift(&command',a)
    f.write_text(txt[:a]+(adapter/'compile.rs').read_text()+txt[b:])

    f=src/'sdk.rs'
    txt=f.read_text().replace('BTreeMap<String, PathBuf>', 'Inputs')
    a=txt.index('fn unique(')
    b=txt.index('impl Graph',a)
    txt=txt[:a]+(adapter/'sdk.rs').read_text()+txt[b:]
    a=txt.index('        let mut roots = ')
    b=txt.index('        for source in self.bundles',a)
    txt=txt[:a]+(adapter/'link.rs').read_text()+txt[b:]
    f.write_text(txt.replace('embed(&self.frameworks,','embed(self.frameworks.values(),'))
    f=src/'frameworks.rs'
    txt=f.read_text().replace('fn embed(', "fn embed<'a>(").replace('paths: &BTreeMap<String, PathBuf>',"paths: impl Iterator<Item=&'a Path>")
    f.write_text(txt.replace('for path in paths.values()', 'for path in paths').replace('archives.push(path.clone())','archives.push(path.to_owned())'))

    f=src/'local.rs'
    txt=f.read_text()
    a=txt.index('        let grants = access')
    b=txt.index('        for view in plan.views',a)
    c=txt.index('        for name in schema',b)
    d=txt.index('        result.graph.select',c)
    projected=txt[:a]+(adapter/'provider.rs').read_text()+txt[b:c]+txt[d:]
    projected=projected.replace('Vec<super::calls::Operation>', 'Vec<u8>')
    projected=projected.replace('providers: Vec<Provider>,','provider_rows: Vec<u8>,\n    #[cfg(test)] providers: Vec<BindingProbe>,')
    projected=projected.replace('self.providers.len()','self.provider_rows.len()').replace('self.providers.is_empty()', 'self.provider_rows.is_empty()')
    projected=projected.replace('    let mut seen = BTreeMap::new();','')
    for first,last,file in [
        ('struct Provider {','pub fn has_calls','providers'),
        ('        let stem = codegen::pascal_slug','        let schema = local::load','claim'),
        ('        result.graph.select','    }\n    result\n        .routes','publish'),
        ('            for provider in &self.providers {','            let mut libs','directories'),
        ('            for provider in &self.providers {','            args.extend(libs)','jobs')]:
        start=projected.index(first)
        projected=projected[:start]+(adapter/(file+'.rs')).read_text()+projected[projected.index(last,start):]
    f.write_text(projected)

    f=src/'sdk.rs'
    txt=f.read_text()
    a=txt.index('        let mut dependencies = ')
    b=txt.index('        for (path, bytes)',a)
    f.write_text(txt[:a]+(adapter/'manifest.rs').read_text()+txt[b:])

    f=src/'local.rs'
    txt=f.read_text()
    a,b,c,d=attachment(txt)
    f.write_text(txt[:a]+(adapter/'attach.rs').read_text()+txt[b:c]+
        '            registry=super::bridge::text(|dst|super::bridge::ffi::at_packages_attach(4+self.calls as u8,&[],dst));'+txt[d:])
    f=src/'frameworks.rs'
    txt=f.read_text()
    a=txt.index('        let (arch, os)')
    b=txt.index('        let name = path',a)
    txt=txt[:a]+(adapter/'images.rs').read_text()+txt[b:]
    a=txt.index('        let id = match')
    b=txt.index('        if tool(&["otool"',a)
    txt=txt[:a]+"""        let mut desc=vec![];
        super::bridge::field(&mut desc,name);
        if let Some(v)=&current {super::bridge::field(&mut desc,v);}
        let id=super::bridge::text(|dst|super::bridge::ffi::at_packages_image(1,&desc,dst));
"""+txt[b:]
    a=txt.index('        let dependencies = tool')
    b=txt.index('        let plist = path',a)
    txt=txt[:a]+"""        let output=tool(&["otool","-arch",arch,"-L",input])?;
        let dependencies=super::bridge::write(|dst|
            super::bridge::ffi::at_packages_image(2,output.as_bytes(),dst));
"""+txt[b:]
    a=txt.index('        let (base, rpath)')
    b=txt.index('        let root = base.join',a)
    txt=txt[:a]+"""        let base=if triple.contains("-apple-macos"){
            resources.parent().ok_or("expected Contents/Resources")?
        }else{resources};
"""+txt[b:]
    a=txt.index('        for framework in &dynamic')
    b=txt.index('\n    }',a)
    txt=txt[:a]+(adapter/'embed.rs').read_text()+txt[b:]
    a=txt.index("struct Framework<'a>")
    b=txt.index("fn check_tree",a)
    txt=txt[:a]+(adapter/'staging.rs').read_text()+txt[b:]
    a=txt.index("impl<'a> Framework<'a>")
    b=txt.index('        let target=',a)
    txt=txt[:a]+'''fn inspect(path:&Path,triple:&str)->Result<Option<Vec<u8>>,String>{
'''+txt[b:]
    a=txt.index('        Ok(Some(Self {')
    b=txt.index('pub(super) fn embed',a)
    txt=txt[:a]+'''        Ok(Some(image_row(path,name,current.as_deref(),arch,fat,&id,&dependencies)))
}
'''+txt[b:]
    f.write_text(txt.replace('Framework::inspect(path, triple)','inspect(path, triple)').replace('dynamic.push(framework)','dynamic.extend(framework)'))

    shutil.copyfile(adapter/'constants.rs',work/'constants.rs')
    subprocess.run(['rustc','--edition=2021','-Awarnings','constants.rs','-L','.','-lstatic=packages'],cwd=work,check=True)
    values=subprocess.check_output([work/'constants'],text=True).splitlines()
    f=src.with_suffix('.rs')
    txt=f.read_text()
    f.write_text(txt[:txt.index('pub const NATIVE_VIEW_HOOKS')]+values[0]+'\n\n'+txt[txt.index('/// Exercise the production graph'):])
    txt=calls.read_text()
    a=txt.index('pub const WORKER')
    b=txt.index('pub(super) fn adapter(')
    c=txt.index('pub(super) const HOST')
    d=txt.index('pub(super) fn registry')
    e=txt.index('pub const VIEW_ONLY_ACK')
    g=txt.index('pub(crate) fn pump')
    calls.write_text(txt[:a]+'\n'.join(values[1:])+'\n'+txt[b:c]+txt[d:e]+txt[g:])

def integrated():
    import tracking
    tracking.instrument(sys.modules[__name__])
    install()
    subprocess.run([os.sys.executable,'-B','oracle/audit.py'],check=True)
    results=[]
    for name,args in [('library',['--lib','--','native_views::','--test-threads=1']),
                      ('native_swift',['--lib','--','native_views::','--ignored','--test-threads=1']),('views',['--test','native_views']),('links',['--test','native_input_links'])]:
        results.append(launch(cargo+['exact-apple-tool',*args],name))
    results.append(launch(cargo+['exact-macos','--no-fail-fast','--','--test-threads=1'],'dependent'))
    return results

if __name__=='__main__':
    collect()
