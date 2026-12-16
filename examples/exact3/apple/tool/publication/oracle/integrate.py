"""Build stock and linked tests only in the private copy."""
from pathlib import Path as P
import sys,os,re,subprocess,json,shutil,hashlib
work=P(os.environ['TMPDIR']).resolve()
rust=P(os.environ['RUST_TREE']).resolve()
tree=work/'exact3'
tool=tree/'apple/tool'
src=tool/'src/build'
def prepare():
    if tree.exists():
        assert (work/'owned').is_file() and tree!=rust and tree not in rust.parents
        shutil.rmtree(tree)
    (work/'owned').touch()
    if sys.platform=='darwin' and not (rust/'target').exists() and not (rust/'.git').exists():
        subprocess.run(['cp','-cR',str(rust),str(tree)],check=True)
    else:
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda d,n:{'.git','target'} if P(d)==rust else set())
    # Clones preserve the pin's mtimes. Force Cargo to regenerate the
    # stock image includes after a previous run installed the peer adapter.
    (tree/'apple/images/build.rs').touch(exist_ok=True)
    subprocess.run(['git','init','-q'],cwd=tree,check=True)

def cargo(name,args,extra=None):
    home=work/'home'
    home.mkdir(exist_ok=True)
    env=os.environ.copy()
    env.setdefault('CARGO_HOME',str(P.home()/'.cargo'))
    env.setdefault('RUSTUP_HOME',str(P.home()/'.rustup'))
    env.update(HOME=str(home),CARGO_NET_OFFLINE='true',TMPDIR=str(work.parent),
               CLANG_MODULE_CACHE_PATH=str(home/'clang'),SWIFT_MODULECACHE_PATH=str(home/'swift'),
               PUBLICATION_WORK=str(work))
    if extra: env.update(extra)
    cmd=['cargo',args[0],'--offline','--locked',*args[1:]]
    log=work/(name+'.log')
    with log.open('w') as f:
        code=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
    raw=log.read_text(errors='replace').replace(str(work),'$WORK').replace(str(work.parent),'$TARGET')
    row=dict(command=' '.join(cmd),status=code)
    sums=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',raw)
    if sums:
        for i,key in enumerate(('passed','failed','ignored','measured','filtered')):
            row[key]=sum(int(s[i]) for s in sums[-1:])
    row['failures']=re.findall(r'^test (\S+) \.\.\. FAILED',raw,re.M)
    if code: row['output']=raw[-2500:]
    print(name,row,flush=True)
    (work/(name+'.json')).write_text(json.dumps(row,indent=2))
    return row

def suites(label):
    results=[]
    for target,pkg,opts in [
        ('library','exact-apple-tool',['--lib','--','--test-threads=1','--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
        ('dependent','exact-session-ios',['--lib','--','--test-threads=1']),
        ('carrier','exact-apple-tool',['--test','carrier','--','--skip','carrier_close_and_url_validation']),
        ('build_record','exact-apple-tool',['--test','build_record'])]:
        results.append(cargo(label+target,['test','-p',pkg,*opts]))
    (work/(label+'.json')).write_text(json.dumps(results,indent=2))
    return results
if __name__=='__main__':
    prepare()
    suites('stock')

def examples(refresh):
    # Only open the original private functions for the example. Reference
    # code, tests, Cargo metadata and the linked crate remain byte-identical.
    orig=(rust/'apple/tool/src/build/publication.rs').read_text()
    assert (src/'publication.rs').read_text()==orig
    def part(start,end): return orig[orig.index(start):orig.index(end)]
    code=part('#[cfg(test)]\npub(super) fn plist(', 'pub fn outcome(')+part('pub(super) struct MarkerExpectations','/// A new native selection')
    path=tool/'examples/pub_reference.rs'
    path.parent.mkdir(exist_ok=True)
    path.write_text(P('oracle/example.rs').read_text()+code.replace('#[cfg(test)]','').replace('pub(super) ',''))
    try:
        row=cargo('oracle',['run','-p','exact-apple-tool','--example','pub_reference'])
        assert row['status']==0
        for name in ['manifests.lsrk','markers.lsrk','records.lsrk']:
            saved=P('oracle')/name
            if refresh: shutil.copy(work/name,saved)
            assert saved.read_bytes()==(work/name).read_bytes()
        return row
    finally:
        path.unlink()

def join():
    env=dict(os.environ,AT_WORK=str(work))
    if env.get('AT_SDKROOT'):env['SDKROOT']=env['AT_SDKROOT']
    subprocess.run([sys.executable,'-B','publication/oracle/join.py'],cwd='..',env=env,check=True)
    return json.loads((work/'join.json').read_text())

def overlay():
    folder=P('oracle/adapter')
    shutil.copy(folder/'build.rs',tool)
    (src/'publication_k.rs').write_text('include!(concat!(env!("PUBLICATION_WORK"), "/joined/abi/apple_join.rs"));\npub mod walk;\n')
    (src/'publication_k').mkdir(exist_ok=True)
    shutil.copy(folder/'walk.rs',src/'publication_k')
    build=tool/'src/build.rs'
    build.write_text((rust/'apple/tool/src/build.rs').read_text()+'\npub(crate) mod publication_k;\n')
    r=(rust/'apple/tool/src/build/resident.rs').read_text()
    a=r[r.index('#[derive(Default)]'):r.index('fn inspect(')]
    a=a.replace('match self.0.len() {','match k::at_resident_finish(self.0.len().try_into().unwrap()).unwrap() {')
    adapter=(folder/'resident.rs').read_text().replace('// ADMISSION_TYPES',a)
    query=P('../selection/oracle/adapter/queries.rs').read_text()
    start=query.index('pub(crate) fn app_sources(')
    source=query[query.index('{',start)+1:query.index('\n}',start)]
    assert 'at_selection_wire_sources' in source
    adapter=adapter.replace('// SELECTION_SOURCES',source.replace('crate::at_bridge::','k::'))
    (src/'resident.rs').write_text(adapter+'\n'+r[r.index('#[cfg(test)]'):])
    p=(rust/'apple/tool/src/build/publication.rs').read_text()
    out=(folder/'publication.rs').read_text()
    for name,lo,hi in [('MARKER_LAYOUT','pub(super) struct MarkerExpectations','pub(super) fn verify_executable_markers'),
                        ('MARKER_DIAGNOSTIC','pub(super) fn check_executable_markers','/// A new native selection')]:
        assert '// '+name in out
        out=out.replace('// '+name,p[p.index(lo):p.index(hi)])
    (src/'publication.rs').write_text(out)
    for row in P('coverage.csv').read_text().splitlines()[1:]:
        path,_,kind,*_=row.split(',')
        if kind=='test': assert (tree/path).read_bytes()==(rust/path).read_bytes()

def sdk_cases(prefix=''):
    """Local linking and signing only. No simulator session or loopback."""
    if sys.platform!='darwin':
        return []
    rows=[]
    for name,filters in [
        ('build_record',['resident_build_records_the_selected_archive']),
        ('carrier',['carrier_device_bytes','launch_link_products','device_development_links_launch_marks'])
    ]:
        rows.append(cargo(prefix+'sdk_'+name,['test','-p','exact-apple-tool','--test',name,
                                       '--','--ignored','--test-threads=1',*filters]))
    (work/(prefix+'sdk.json')).write_text(json.dumps(rows,indent=2))
    return rows
