import os, re, shutil, subprocess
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
    (tool/'build.rs').unlink(missing_ok=True)
    shutil.copyfile(adapter/'frames.rs',src/'frames.rs')
    shutil.copyfile(adapter/'schema.rs',src/'schema.rs')
    append(src.with_suffix('.rs'),'mod bridge; mod schema;\n')

def append(path,code):
    with path.open('a') as f: f.write('\n'+code+'\n')

def collect():
    prepare()
    (src/'bridge.rs').write_text('include!("frames.rs");\n')
    append(src/'routes.rs','pub(super) fn oracle_mapper(r:&BTreeMap<String,String>,c:&BTreeSet<String>,m:bool)->String{mapper(r,c,m)}')
    append(src.with_suffix('.rs'),'#[cfg(test)] mod probe;')
    append(src/'frameworks.rs','#[cfg(test)] pub(super) fn oracle_version(s:&str)->Result<[u32;3],String>{version(s)}')
    append(src/'local.rs',Path('oracle/flags.rs').read_text())
    shutil.copyfile('oracle/extra.rs',src/'extra.rs')
    shutil.copyfile('oracle/directory.rs',src/'directory_vectors.rs')
    shutil.copyfile('oracle/probe.rs',src/'probe.rs')
    v=work/'vectors.tsv'
    v.unlink(missing_ok=True)
    command=cargo+['exact-apple-tool','--lib','--','native_views::probe::harvest_packages']
    result=launch(command,'harvest')
    if result['passed']!=1 or result['exit']: raise RuntimeError('oracle failed')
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
    totals=dict(command=' '.join(command),exit=r.returncode,
                **dict(zip(['passed','failed','ignored'],map(int,counts[-1] if counts else [0]*3))))
    if r.returncode or not counts:
        totals['output']=text[-3000:].replace(str(work),'$WORK')
        totals['exit']=r.returncode or 1
    print(totals,flush=True)
    return totals

def install():
    prepare()
    for f in ['bridge.rs','build.rs']:
        shutil.copyfile(adapter/f,(tool if f=='build.rs' else src)/f)
    shutil.copyfile(work/'abi/packages.rs',src/'packages.rs')
    routes=src/'routes.rs'
    routes.write_text((adapter/'routes.rs').read_text()+'\n'+'#[cfg(all(test'+routes.read_text().split('#[cfg(all(test',1)[1])
    calls=src/'calls.rs'
    shutil.copyfile(adapter/'views.rs',src/'views.rs')
    original=calls.read_text()
    original=original[:original.index('fn record(')]+(adapter/'calls.rs').read_text()+original[original.index('pub(super) struct Operation'):]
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
    a=txt.index('    if !packages.selected()')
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

    f=src/'reuse.rs'
    txt=f.read_text()
    a=txt.index('    if flags')
    b=txt.index('        command.extend',a)
    txt=txt[:a]+'    if super::bridge::ffi::at_packages_cache_flags(help.as_bytes()).unwrap() {\n'+txt[b:]
    txt=txt.replace('help.contains("-fcache-compile-job") && help.contains("-fcas-path")','super::bridge::ffi::at_packages_clock_object(help.as_bytes()).unwrap()')
    a=txt.index('    let mut command = Vec::new();',txt.index('fn host_command'))
    b=txt.index('    if !command.iter()',a)
    f.write_text(txt[:a]+(adapter/'reuse.rs').read_text()+txt[b:])

def integrated():
    install()
    results=[]
    for name,args in [('library',['--lib','--','native_views::','--test-threads=1']),
                      ('views',['--test','native_views']),('links',['--test','native_input_links'])]:
        results.append(launch(cargo+['exact-apple-tool',*args],name))
    results.append(launch(cargo+['exact-macos','--lib','--','--test-threads=1'],'dependent'))
    return results

if __name__=='__main__':
    collect()
