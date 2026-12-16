import os, sys, re, platform, hashlib, subprocess, shutil, json
from pathlib import Path
from collections import Counter
from adapter import integrate

from assembly import here,group,lower,library
env=os.environ
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
work=Path(env['CARGO_TARGET_DIR']).resolve()/'cl_diagnostics'/mode
if mode=='probe':work=work/env.get('CD_TRIAL','trial')
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
laser=env['LASER']
evidence=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],host=platform.platform())
# On macOS use the SDK's own linker, including for Laser test subprocesses.
if sys.platform=='darwin':
    linker=subprocess.check_output(['xcrun','--find','ld'],text=True).strip()
    host=work/'host-tools'
    host.mkdir(exist_ok=True)
    alias=host/'ld64.lld'
    alias.unlink(missing_ok=True)
    alias.symlink_to(linker)
    env['PATH']=str(host)+os.pathsep+env['PATH']
    evidence['linker']='xcrun --find ld'
commands=[]
def run(tag, cmd, cwd=work, fail=False):
    if tag.startswith('skip-integrated-'):
        if tag=='skip-integrated-8':commands.append('warnings::audit::entries --exact with CD_BYPASS for integrated skips')
    elif '--exact' in cmd:
        if 'oracle/adapter/rows.rs abi_guard per operation with and without CD_BYPASS' not in commands:commands.append('oracle/adapter/rows.rs abi_guard per operation with and without CD_BYPASS')
    elif not tag.startswith('skip'): commands.append(' '.join(str(x).replace(laser,'laser').replace(str(work),'.').replace(str(here),'oracle') for x in cmd))
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(tag+'.log')).write_text(p.stdout)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:])
        sys.exit(f'{tag} failed ({p.returncode})')
    return p.stdout

def stage():
    if not env.get('RUST_TREE'):
        sys.exit('Set RUST_TREE to the pinned Rust workspace for this check')
    tree=Path(env['RUST_TREE']).resolve()
    ref=work/'rust'
    if ref.exists(): shutil.rmtree(ref)
    shutil.copytree(tree,ref,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # Cargo shares the package build-script cache across staged roots.
    # The tags adapter reads a patterns file containing the original match data.
    crate=ref/"contract/lower"
    shutil.copyfile(crate/"src/tags.rs",crate/"src/patterns.txt")
    (crate/"build.rs").touch()
    return ref,ref/'contract/lower/src'

cargo=['cargo','test','--offline','--locked','-p','contract-lower']
def harvest():
    ref,src=stage()
    integrate.link(work,ref,src)
    integrate.install(src,test=True)
    integrate.install_entries(src)
    test=(src.parent/'tests/authoring_diagnostics.rs').read_text()
    events,fixture=re.search(r'for bad in (\[.*?\]) \{\s+let src = format!\(\s+(".*?")\s+\);',test,re.S).groups()
    path=src/'lint'
    path.mkdir(exist_ok=True)
    (path/'events.rs').write_text(events)
    (path/'fixture.rs').write_text(fixture)
    case=test[test.index('fn compile_err'):].replace('contract_lower::','crate::').replace('contract_syntax::parse(', 'parse_case(')
    case='''
mod authored {
    fn parse_case(src:&str)->Result<contract_syntax::File,contract_syntax::SyntaxError>{
        Ok(super::file(src))
    }
    '''+case+'\n}\n'
    (path/'capture.rs').write_text((here/'harvest.rs').read_text()+case)
    with (src/'lint.rs').open('a') as f:f.write('\n#[cfg(test)] pub(crate) mod capture;\n')
    w=src/'warnings'
    case=re.search(r'clock_warnings_need_room.*?parse\(\s*(".*?"),', (src/'warnings.rs').read_text(),re.S)[1]
    (w/'clock_case.rs').write_text(case)
    shutil.copyfile(here/'warning_cases.rs',w/'capture.rs')
    with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] pub(crate) mod capture;\n')
    if mode in ('generated','check'):
        shutil.copyfile(here/'generated.rs',w/'generated.rs')
        with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] mod generated;\n')
        counts=work/'counts'
        counts.unlink(missing_ok=True)
        env['CD_GENERATED']=str(counts)
        trees=work/'trees'
        trees.unlink(missing_ok=True)
        env['CD_TREES']=str(trees)
        log=run('generated',cargo+['--lib','--jobs','1','--release','--config=profile.release.opt-level=3','warnings::generated::generated','--','--test-threads=1'],ref)
        assert 'generated_limits ... ok' in log
        tree_seed,tree_n=map(int,trees.read_text().split())
        assert tree_n==1000000
        evidence['trees']=dict(seed=tree_seed,lint=tree_n,warnings=tree_n)
        print(evidence['trees'],flush=True)
        seed,n,literal=map(int,counts.read_text().split())
        assert n>=1000000 and 0<literal<n
        evidence['generated']=dict(seed=seed,style=n,colour=n,literal=literal,malformed_tree=n,invalid_utf8=n)
        print(evidence['generated'],flush=True)
        if mode=='generated':sys.exit()
    capture=work/'capture.tsv'
    capture.unlink(missing_ok=True)
    env['CD_CAPTURE']=str(capture)
    trace=work/'protocol.tsv'
    trace.unlink(missing_ok=True)
    env['CD_PROTOCOL']=str(trace)
    calls=work/'reference.trace'
    calls.unlink(missing_ok=True)
    env['CD_TRACE']=str(calls)
    log=run('reference',cargo+['--lib','::capture::'],ref)
    assert 'harvest_authoring ... ok' in log
    for key in ('CD_CAPTURE','CD_PROTOCOL','CD_TRACE'):env.pop(key)
    rust=set(capture.read_text().splitlines(True))
    traces=set(trace.read_text().splitlines(True))
    raw=''.join(sorted(l[:-1]+'-\n' if l.endswith('\t\n') else l for l in rust|traces))
    evidence['oracle']=dict(tests=int(re.search(r'test result: ok. (\d+) passed',log)[1]),rust_answers=len(rust),additional_protocol=len(traces-rust))
    print(evidence['oracle'],flush=True)
    if mode=='check':
        integrate.check_entries(ref,work,run,original=True)
        binary=re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
        args=[binary,'--exact','diagnostics_rows::abi_guard']
        env['CD_INPUT']=str(vectors)
        ops=sorted({int(l.split('\t')[0]) for l in raw.splitlines() if not l.endswith('\t-')})
        assert ops==list(range(1,28)),ops
        for op in ops:
            env['CD_PROBE']=str(op)
            assert 'diagnostics_rows::abi_guard ... ok' in run('guard'+str(op),args,ref)
            env['CD_BYPASS']=str(op)
            assert 'bypass detected for operation '+str(op) in run('bypass'+str(op),args,ref,fail=True)
            del env['CD_BYPASS']
        evidence['bypass_refusals']=ops
        # The same skips must also break the real adapter comparisons.
        counts=Counter(calls.read_bytes())
        assert sorted(counts)==ops,counts
        evidence['reference_calls']=counts
        skipped=[]
        commands.append('contract-lower lib ::capture:: with CD_BYPASS per operation')
        env['CD_CAPTURE']=str(work/'negative.tsv')
        Path(env['CD_CAPTURE']).unlink(missing_ok=True)
        for op in ops:
            env['CD_BYPASS']=str(op)
            log=run('skip'+str(op),[binary,'::capture::'],ref,fail=True)
            assert 'test result: FAILED' in log and '::capture::' in log
            skipped.append(op)
        del env['CD_BYPASS']
        commands.append('contract-lower lib ::capture:: with CD_DISCARD per operation')
        discarded=[]
        for op in ops:
            env['CD_DISCARD']=str(op)
            log=run('skip-reply'+str(op),[binary,'::capture::'],ref,fail=True)
            assert 'test result: FAILED' in log and '::capture::' in log
            discarded.append(op)
        for key in ('CD_DISCARD','CD_CAPTURE'):env.pop(key)
        evidence['discarded_replies']=discarded
        evidence['adapter_skips']=skipped
        print('adapter skips refused',len(skipped),flush=True)
        for key in ('CD_INPUT','CD_PROBE'):env.pop(key)
        # Lookup is now internal in the K navigation visitor. Exercise
        # the parent helper against its unmodified Rust equivalent too.
        fixture=['--exact','warnings::capture::passes']
        commands.append('warnings::capture::passes --exact with and without CD_BYPASS=17')
        env['CD_TRACE']=str(work/'passes.trace')
        Path(env['CD_TRACE']).unlink(missing_ok=True)
        assert 'warnings::capture::passes ... ok' in run('lookup',[binary,*fixture],ref)
        assert 17 in Path(env.pop('CD_TRACE')).read_bytes()
        env['CD_BYPASS']='17'
        assert 'warnings::capture::passes ... FAILED' in run('lookup-bypass',[binary,*fixture],ref,fail=True)
        del env['CD_BYPASS']
        evidence['lookup_bypass']='detected by comparison with warnings.rs'
    return raw

def digest(b):return hashlib.sha256(b).hexdigest()
def literal(s):return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'
def suite(raw):
    t=(here/'tests.lsrk').read_text()
    import struct
    batches=[]
    for i,line in enumerate(raw.splitlines(),1):
        op,d,want=line.split('\t')
        if want=='-':want=''
        if not batches or len(batches[-1])>16000 or i%48==0:batches.append(bytearray())
        batches[-1].extend(struct.pack('<IIII',int(op),i,len(d)//2,len(want)//2))
        batches[-1].extend(bytes.fromhex(d+want))
    for i,batch in enumerate(batches):
        t+=f'\npub fn test_cl_diagnostics_{i}() -> bool:\n  facets no_gc, fuel\n  return cl_diagnostics_batch({literal(batch.hex())})==0\n'
    return t

if mode=='sweep':
    import sweep
    print(sweep.verify(work))
    sys.exit()
if mode=='audit':
    import audit
    audit.refuse(group,work)
    sys.exit()
vectors=here/'vectors.tsv'
evidence['base'],source=library(work,mode in ('integration','check','combined','k'))
(work/'diagnostics.lsrk').write_text(source)
build=[laser,'build','diagnostics.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libdiagnostics.a']
if mode=='faults':
    import faults
    faults.refuse(work,laser,source,vectors.read_text(),suite);sys.exit()
if mode=='probe':
    import probe
    probe.replay(work,here,source,vectors.read_text(),lambda cmd,tag:run(tag,cmd));sys.exit()
if mode!='sample':
    log=run('build',build)
    print(log[-300:],flush=True)
    a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    evidence['rung1']=dict(approved=a,residual=n-a)
    commit=re.search(r'laserc \(git ([a-f0-9]+)\)',(work/'abi/diagnostics.c').read_text())[1]
    assert env['K_PIN'].startswith(commit),commit
    evidence['emitted_commit']=commit
if mode in ('build','combined'):sys.exit()
if mode=='stress':
    ref,src=stage()
    integrate.link(work,ref,src)
    integrate.install(src,test=True)
    (src/'lint').mkdir(exist_ok=True)
    shutil.copyfile(here/'stress.rs',src/'lint/stress.rs')
    with (src/'lint.rs').open('a') as f:f.write('\n#[cfg(test)] mod stress;\n')
    log=run('stress',cargo+['--lib','--jobs','1','lint::stress::stress','--','--nocapture'],ref)
    assert 'lint::stress::stress ... ok' in log
    print(log[-500:])
    sys.exit()
if mode=='bench':
    import bench
    bench.benchmark(work,run,stage);sys.exit()
if mode=='integration':
    integrate.integration(work,run,stage);sys.exit()
if mode in ('record','check','generated'):
    raw=harvest()
    if mode=='record':
        (work/'vectors.tsv').write_text(raw)
        sys.exit()
    assert vectors.read_text()==raw,'Rust vector drift'
else:raw=vectors.read_text()
if mode=='check':
    import visits
    evidence['function_calls']=visits.verify(group,work,raw,run)
tests=suite(raw)
(work/'tests.lsrk').write_text(source+'\n'+tests)
import report
commands.append('laser test tests.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000')
passed=report.verify(work,laser,'tests.lsrk','tests')
total=len(passed)
print('three arms',total,'passed',flush=True)
if mode=='sample':sys.exit()
names=re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',source+'\n'+tests)
assert sorted(names)==sorted(passed)
evidence['vendored_tests']=[name for name in names if not name.startswith('test_cl_diagnostics_')]
(work/'wasm.lsrk').write_text(source+'\n'+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
wasm=[laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',*[item for name in names for item in ('--wasm-export','laser_'+name)]]
wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',run('wasm',wasm)).groups())
print(run('node',['node',here/'wasm.js',str(total)]))
evidence['rung1'].update(wasm_approved=wa,wasm_residual=wt-wa)
if mode=='k':sys.exit()
import faults
commands.append('laser test faults.lsrk --json --pilot-fuel 200000000 --native-timeout-ms 3600000')
refused=faults.refuse(work,laser,source,raw,suite)
evidence['rung3']=integrate.integration(work,run,stage)
import sweep
evidence['sweep']=sweep.verify(work)
evidence.update(rust=run('rustc',['rustc','--version']).strip(),compiler_sha256=digest(Path(laser).read_bytes()),
    source=digest(source.encode()),types=digest((work/'types.lsrk').read_bytes()),vectors=digest(raw.encode()),commands=commands)
evidence['rung2']=dict(tests=total,wasm=total,vectors=Counter(l.split('\t')[0] for l in raw.splitlines()),refused=refused)
evidence['tests_sha256']=digest((here/'tests.lsrk').read_bytes())
report=work/'evidence.json'
report.write_text(json.dumps(evidence,indent=2)+'\n')
# The parent runner removes the receipt from its own staged copy.
# An existing receipt belongs to the checkout and stays untouched.
if not (group/'evidence.json').exists():
    shutil.copyfile(report,group/'evidence.json')
print('receipt',report)
