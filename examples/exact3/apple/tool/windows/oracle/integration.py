from pathlib import Path
import os,re,subprocess,json,shutil,platform
work=Path(os.environ['WINDOWS_WORK']).resolve()
tree=work/'integration'
tool=tree/'apple/tool'
root=Path.cwd()
home=work/'home'
home.mkdir(exist_ok=True)
env=dict(os.environ, CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
         RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')), HOME=str(home),
         CLANG_MODULE_CACHE_PATH=str(home/'clang'),SWIFT_MODULECACHE_PATH=str(home/'swift'),
         TMPDIR=os.environ.get('LANE_ROOT',str(work))+'/scratch' if os.environ.get('LANE_ROOT') else str(work),CARGO_NET_OFFLINE='true',
         CARGO_TARGET_DIR=str(work/'linked-target'),CARGO_PROFILE_TEST_DEBUG='0')
def suite(mode,name,package,flags):
    cmd=['cargo','test','--offline','--locked','-p',package,*flags,'--','--test-threads=1']
    if name=='scroll_p9':
        cmd+=['--ignored','--exact','ios_scroll_edge_p9_linked_binary_symbol_gate']
    if name=='library':
        cmd+=['--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']
    log=work/(mode+'-'+name+'.log')
    print(mode,' '.join(cmd),flush=True)
    with log.open('w') as f:
        code=subprocess.call(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out',output)
    if flags: counts=counts[-1:]
    record=dict(cmd=' '.join(cmd),exit=code,suites=len(counts),
                failures=re.findall(r'^test (\S+) \.\.\. FAILED',output,re.M))
    for i,key in enumerate(['passed','failed','ignored','filtered']):
        record[key]=sum(int(c[i]) for c in counts)
    if code or not counts:
        record['output']=output[-3000:].replace(str(work),'$WINDOWS_WORK').replace(str(work.parent.parent),'$SCRATCH').replace(os.environ['RUST_TREE'],'$RUST_TREE')
    print({k:v for k,v in record.items() if k!='output'},flush=True)
    return record

def tests(mode):
    tasks=[('library','exact-apple-tool',['--lib']),('dependent','exact-macos',[])]
    if platform.system()=='Darwin':
        tasks.extend((name,'exact-apple-tool',['--test',name]) for name in ('motion_ios','scroll_edge'))
        tasks.append(('scroll_p9','exact-apple-tool',['--test','scroll_edge']))
    result={}
    for name,pkg,flags in tasks:
        result[name]=suite(mode,name,pkg,flags)
        (work/(mode+'.json')).write_text(json.dumps(result,indent=2))
    return result

adapter=root/'oracle/adapter'
src=tool/'src'
build=src/'build'
reference=Path(os.environ['RUST_TREE']).resolve()/'apple/tool/src'
entries={}
def install(trace=False):
    from fixtures import harness
    # Constants in the Rust API are the only results read at build time.
    subprocess.run(['rustc','--edition=2021','-Awarnings',str(adapter/'constants.rs'),'-L','.','-l','static=windows','-o','constants'],cwd=work,env=env,check=True)
    subprocess.run(['./constants'],cwd=work,env=env,check=True)
    shutil.copyfile(adapter/'build.rs',tool/'build.rs')
    (src/'lib.rs').write_bytes((reference/'lib.rs').read_bytes()+b'\nmod windows_abi;\n')
    bridge=(adapter/'bridge.rs').read_text()
    if trace:
        abi=(work/'abi/windows.rs').read_text()
        def trace_call(m):
            name=m[2]
            trace=m[1]+' eprintln!("K '+name+'");'
            if name=='at_motion_wire_step':
                mutate='if job[3]!=0 { job[3]=0; eprintln!("changed '+name+'"); }'
            elif 'LaserMutSlice { ptr: dst.' in trace:
                mutate='if out_ret>0 && !dst.is_empty() { dst[0]^=1; eprintln!("changed '+name+'"); }'
            else:
                return trace
            return trace+' if st==0 && std::env::var("WINDOWS_CHANGE").as_deref()==Ok("'+name+'") { '+mutate+' }'
        abi=re.sub(r'(let st = unsafe \{ laser_(at_\w+)\(.*?;)',trace_call,abi)
        bridge=abi+'\n'+bridge.split('\n',1)[1]
    (src/'windows_abi.rs').write_text(bridge)
    shutil.copyfile(reference/'build/swift_hooks.rs',build/'swift_hooks.rs')
    harness(tool,root)
    if not trace:
        (build/'swift_hooks.rs').write_text((build/'swift_hooks.rs').read_text().replace('#[path="windows_reference.rs"] mod windows_reference;',''))
        (build/'windows_reference.rs').unlink()
        (build/'windows_cases.in').unlink()
    for file,ends in [('motion.rs',[27,48,73]),('window_hooks.rs',[12,33,91,132,256,306,417,605,620,633,666,718,747])]:
        original=(reference/'build'/file).read_text().splitlines(keepends=True)
        code=(adapter/file).read_text().replace('// OWNER_LAYOUT',''.join(original[307:324]))
        if trace:
            if file=='window_hooks.rs':
                code+='\nuse std::fmt::Write;\n'+''.join(original[34:65]+original[606:612])
            else:
                code+='\nuse std::fs;\n'
            # Only the negative-control binary contains the original bodies.
            functions=list(re.finditer(r'^( *)pub\(\w+\) fn (\w+)[^{]+\{',code,re.M))
            assert len(functions)==len(ends)
            for m,end in reversed(list(zip(functions,ends))):
                label=m[2]
                before=''.join(original[:end])
                body=before[before.rindex('fn '+label+'('):].split('{',1)[1].rsplit('}',1)[0]
                start=m.end()
                stop=code.index('\n'+m[1]+'}',start)
                target=re.findall(r'k::(at_\w+)\(',code[start:stop])
                assert target
                entries[label]=target[0]
                # Also run the complete adapter on private output arguments and
                # discard it before returning the stock body. Its trace alone
                # must never be enough to pass the sensitivity check.
                shadow=''
                if 'sources: &mut' in m[0]: shadow+='let sources=&mut sources.clone();\n'
                if 'out: &mut String' in m[0]: shadow+='let out=&mut out.clone();\n'
                if label=='select_chrome_badges': shadow+='let saved=self.chrome_badges;\n'
                ret=m[0].split(') -> ')[-1].split('{')[0].strip() if ') -> ' in m[0] else '()'
                discard=shadow+'let _=(|| -> '+ret+' {'+code[start:stop]+'})();'
                if label=='select_chrome_badges': discard+='self.chrome_badges=saved;'
                control='if std::env::var("WINDOWS_DISCARD").is_ok() {\n'+discard+'\n}'
                code=code[:start]+'\nif std::env::var("WINDOWS_BYPASS").as_deref()==Ok("'+label+'") {\n'+control+'\n'+body+'\n} else {\n'+code[start:stop]+'\n}'+code[stop:]
        (build/file).write_text(code)
    for file in ['src/build/window_hooks_tests.rs','src/build/scroll_hooks_tests.rs','tests/motion_ios.rs',
                 'tests/motion_ios/probe.rs','tests/motion_ios/probe_round3.rs','tests/scroll_edge.rs']:
        assert (tool/file).read_bytes()==(reference.parent/file).read_bytes()

def probes():
    install(True)
    cmd=['cargo','test','--offline','--locked','-p','exact-apple-tool','--lib','--no-run','--message-format=json']
    p=subprocess.run(cmd,cwd=tree,env=env,text=True,capture_output=True)
    bins=[]
    errors=[]
    for line in p.stdout.splitlines():
        data=json.loads(line)
        if data.get('executable'): bins.append(data['executable'])
        if data['reason']=='compiler-message': errors.append(data['message']['rendered'])
    (work/'probe-build.log').write_text(p.stderr+'\n'.join(errors))
    if p.returncode: raise RuntimeError((work/'probe-build.log').read_text()[-3500:])
    binary,=bins
    vector_path=work/'trace.json'
    def run(bypass='',change='',discard=False):
        provider=vector_path.with_suffix('.providers.json')
        for f in (vector_path,provider):
            if f.exists(): f.unlink()
        settings=dict(env,WINDOWS_ROWS=str(vector_path),WINDOWS_BYPASS=bypass,WINDOWS_CHANGE=change)
        if discard: settings['WINDOWS_DISCARD']='1'
        result=subprocess.run([binary,'windows_reference::windows_reference','--nocapture'],env=settings,cwd=tree,capture_output=True,text=True,timeout=120)
        log=result.stderr+result.stdout
        (work/('trace-'+bypass+'-'+change+'.log')).write_text(log)
        if change: assert 'changed '+change in log.splitlines(),change
        if result.returncode or '1 passed' not in log:
            if change and not discard and 'panicked at' in log: return {},False
            raise RuntimeError(log[-2000:])
        same=vector_path.read_bytes()==(root/'oracle/vectors.json').read_bytes() and provider.read_bytes()==(root/'oracle/providers.json').read_bytes()
        return {name:log.splitlines().count('K '+call) for name,call in entries.items()},same
    calls,same=run()
    assert same and all(calls.values()),calls
    sensitive=[]
    discarded=[]
    for label,call in entries.items():
        observed,same=run(label)
        assert same and observed[label]==0 and all(v for k,v in observed.items() if k!=label),observed
        _,unchanged=run(change=call)
        assert not unchanged,('K answer unused',label)
        sensitive.append(label)
        observed,unchanged=run(label,call,True)
        assert observed[label] and unchanged,('discard control',label)
        discarded.append(label)
    print('Observed and refused',calls,flush=True)
    install(False)
    return dict(command=' '.join(cmd),calls=calls,refused=len(calls),sensitive=sensitive,discard_refused=discarded)

def prepare():
    source=Path(os.environ['RUST_TREE']).resolve()
    assert tree!=source and tree not in source.parents and source not in tree.parents
    # Keep only Cargo's content-addressed product caches at their original
    # absolute paths. Swift sources, link maps, objects and executables must
    # all be produced anew. PID-specific scroll products are never reused.
    saved={}
    if tree.exists():
        assert (work/'.windows-copy').exists()
        for label in ('hello','hello-p9-motion','motion-p9-linked'):
            cache=tree/'target/skelios'/('simulator-'+label+'-core-release')/'rust-core'
            if cache.is_dir() and not cache.is_symlink():
                dest=work/('rust-core-'+label)
                if not dest.exists():
                    cache.rename(dest)
                    saved[cache]=dest
        shutil.rmtree(tree)
    (work/'.windows-copy').touch()
    shutil.copytree(source,tree,symlinks=True,ignore=lambda d,n: {'.git','target'} if Path(d)==source else set())
    subprocess.run(['git','init','-q'],cwd=tree,check=True)
    for cache,dest in saved.items():
        cache.parent.mkdir(parents=True,exist_ok=True)
        dest.rename(cache)
