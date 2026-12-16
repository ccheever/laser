"""Rebuild the board without Rust, replay checked fixtures or run all comparisons."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from join import join
from pack import pack
import canvas, bypass, snapshots, server, receipts, challenge

if not __debug__:
    raise RuntimeError("The comparison requires Python assertions")

env=os.environ
laser=shutil.which(env['LASER'])
assert laser
# Prefer the caller's private target. With only the port tool environment,
# use a fresh directory outside the checkout and print its location.
target=Path(env.get('CARGO_TARGET_DIR') or tempfile.mkdtemp(prefix='studio-')).resolve()
env.setdefault('LASER_CACHE_DIR',str(target/'laser-cache'))
work=target/'studio'
work.mkdir(parents=True,exist_ok=True)
tree=work/'tree'
crate=tree/'studio'
abi=work/'abi'
source=work/'studio.lsrk'
scratch=tempfile.TemporaryDirectory(dir=target,prefix="s")
tmp=Path(scratch.name)
env.update(TMPDIR=str(tmp),K_ABI=str(abi),CARGO_TARGET_DIR=str(target))
mode=sys.argv[1:]
base=snapshots.check(mode in (['replay'],['replay-server']))
raw=join()
report=dict(host=platform.platform(),compiler_pin=env['K_PIN'],base=base,
            compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
            source_sha256=hashlib.sha256(raw.encode()).hexdigest())
section=report['tools']={}
cargo=['cargo','--config','profile.dev.package."*".opt-level=0','--config','profile.dev.debug=0']
def run(*args,cwd=None,extra=None):
    cmd=shlex.join(list(map(str,args))).replace(laser,'$LASER').replace(str(tmp),'$TEMP').replace(str(target),'$CARGO_TARGET_DIR')
    if env.get('RUST_TREE'):
        cmd=cmd.replace(str(Path(env['RUST_TREE']).resolve()),'$RUST_TREE')
    section.setdefault('commands',[]).append(cmd)
    print(cmd,flush=True)
    proc=subprocess.run(args,cwd=cwd,env=dict(env,**(extra or {})),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    if mode not in (['replay'],['replay-server']): (work/'last.log').write_text(proc.stdout)
    if proc.returncode:
        for row in proc.stdout.splitlines():
            if row.startswith('{"reason":"compiler-message"'):
                diag=json.loads(row)['message']
                if diag['level']=='error': print(diag['rendered'],flush=True)
        raise RuntimeError(proc.stdout[-5000:] or f'exit {proc.returncode}')
    return proc.stdout

def install(data,path):
    path.parent.mkdir(parents=True,exist_ok=True)
    if not path.exists() or path.read_text()!=data:
        path.write_text(data)

def compiled(cmd,*args):
    return run(*cargo,cmd,'--offline','--locked',*args,cwd=tree)

def prepare():
    rust=Path(env['RUST_TREE']).resolve()
    report['rust_pin']=run('git','-C',rust,'rev-parse','HEAD').strip() if (rust/'.git').exists() else env['EXACT3_PIN']
    assert report['rust_pin']==env['EXACT3_PIN'], 'reference pin mismatch'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for f in ['src/lib.rs','Cargo.toml','server/Cargo.toml','server/src/main.rs','tests/board.rs','tests/canvas.rs']:
        install((rust/'studio'/f).read_text(),crate/f)
    (crate/'build.rs').unlink(missing_ok=True)
    board=(crate/'tests/board.rs').read_text()
    def function(name):
        return re.search(r'(?ms)^fn '+name+r'\(.*?^}',board)[0]+'\n'
    helpers=function('mock_scenario')
    ex=crate/'examples'
    install(helpers,ex/'inputs.rs')
    inputs=board[board.index('const TOKEN'):board.index('#[derive(Clone, Copy, Debug, Default')]
    inputs+=board[board.index('const LIST'):board.index('/// What a copy opened')]
    install(helpers+inputs,ex/'fixtures.rs')
    for name in ('cases','vectors'):
        install(Path('oracle/'+name+'.rs').read_text(),ex/(name+'.rs'))
    for f in ['tests/board.rs','tests/canvas.rs','server/src/main.rs']:
        assert (crate/f).read_bytes()==(rust/'studio'/f).read_bytes()
    return canvas.harvest(tree)

def isolated(trace=None):
    options={'HOME':str(tmp)}
    if trace: options['STUDIO_TRACE']=str(trace)
    if not env.get('CHROME'):
        chrome=shutil.which('chrome-headless-shell') or shutil.which('chromium') or shutil.which('google-chrome')
        cache=Path.home()/('Library/Caches' if sys.platform=='darwin' else '.cache')/'ms-playwright'
        if not chrome:
            shells=sorted(p for p in cache.glob('chromium_headless_shell-*/*/*')
                          if p.name in ('chrome-headless-shell','headless_shell') and os.access(p,os.X_OK))
            if shells: chrome=str(shells[-1])
        if chrome: options['CHROME']=chrome
    chrome=options.get('CHROME') or env.get('CHROME')
    if chrome: report['browser']=Path(chrome).name
    return options

def snapshot(name,contents):
    path=Path('oracle')/name
    install(contents,work/name)
    assert path.read_text()==contents,f'{name} drifted, inspect {work/name}'
    section[name]=hashlib.sha256(contents.encode()).hexdigest()

def replay_file(root,program,tests):
    names=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    assert names and len(names)==len(set(names))
    body=''.join(f'\tif not {name}(): return {i}\n' for i,name in enumerate(names,1))
    file=root/'replay.lsrk'
    file.write_text(program+'\n'+tests+'\npub fn studio_recheck() -> u32:\n'+body+'\treturn 0\n')
    return int(run(laser,'run',file,'--entry','studio_recheck').strip())

def http_tests():
    return '\n'.join(Path('oracle',f+'.lsrk').read_text() for f in ('http','server-vectors'))

def tests(canvas=True):
    return '\n'.join(Path('oracle',f+'.lsrk').read_text() for f in
        ['replay','vectors','cases','private','extra','carrier','carrier-vectors']+(['canvas','observations'] if canvas else []))

def suite(name,body):
    path=work/(name+'.lsrk')
    path.write_text(raw+'\n'+body)
    result=json.loads(run(laser,'test',path,'--native-timeout-ms','3600000','--json'))
    assert result['ok'] and result['passed']==body.count('pub fn test_')>0
    assert result['test_report_version']>=2 and not result['entry_errors']
    entry,=result['entries']
    assert Path(entry['path']).resolve()==path.resolve() and entry['status']=='complete'
    assert len(entry['tests'])==result['passed'] and all(t['status']=='passed' for t in entry['tests'])
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    section[name]=dict(passed=result['passed'],arms=result['arms'],status=entry['status'])
    print(section[name],flush=True)
    return path

def build():
    source.write_text(raw)
    abi.mkdir(exist_ok=True)
    slots=re.findall(r'const (S[BW]_\w+): u32=(\d+)',raw)
    install(''.join(f'pub const {name}: usize = {value};\n' for name,value in slots),abi/'slots.rs')
    proof=json.loads(run(laser,'verify',source,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    n=proof['lean_approved_sites']
    section.update(approved=n,residual=proof['lean_total_sites']-n)
    run(laser,'build',source,'--release','--lean','--emit-abi',abi,'--static-lib',abi/'libport.a')

def wasm(path,name='suite'):
    version=run('clang','-dumpversion').strip().split('.')[0]
    host=re.search(r'(?m)^host: (.+)$',run('rustc','-vV'))[1]
    bin_dir=Path(run('rustc','--print','sysroot').strip())/'lib/rustlib'/host/'bin'
    linker=shutil.which('wasm-ld') or bin_dir/'rust-lld'
    for bin_name in ['wasm-ld','wasm-ld-'+version]:
        if not (tmp/bin_name).is_symlink(): (tmp/bin_name).symlink_to(linker)
    wasm=work/('studio.wasm' if name=='suite' else 'archive.wasm')
    run(laser,'build',path,'--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=1048576','-o',wasm,extra={'PATH':str(tmp)+os.pathsep+env['PATH']})
    section['cycle_steps']=int(run('node','oracle/cycle.js',wasm).split()[0])
    section['passed']=int(run('node','oracle/wasm.js',wasm).strip().split()[-1])
    assert section['passed']==report['rung2'][name]['passed']

def adapter(record):
    ref=(Path(env['RUST_TREE'])/'studio/src/lib.rs').read_text()
    install(ref,crate/'src/reference.rs')
    for name in ['io','worker','loans']:
        install(Path('oracle/adapter',name+'.rs').read_text(),crate/'src'/(name+'.rs'))
    lib=Path('oracle/adapter/lib.rs').read_text()
    if record:
        lib=lib.replace('include!(concat!(env!("K_ABI"), "/studio.rs"));',Path('oracle/record.rs').read_text())
        assert 'STUDIO_TRACE' in lib
    install(lib,crate/'src/lib.rs')
    install(Path('oracle/adapter/build.rs').read_text(),crate/'build.rs')

def clients(trace=None):
    scope()
    compiled('build','-p','exact-studio','--example','vectors','--example','cases')
    return [run(target/'debug/examples'/name,extra=isolated(trace if name=='cases' else None)) for name in ('vectors','cases')]

def observe():
    lib=crate/'src/lib.rs'
    text=lib.read_text()
    registered='#[path = "../tests/board.rs"]\nmod tests;'
    assert registered in text
    install(text.replace(registered,'mod capture;'),lib)
    install(Path('oracle/capture.rs').read_text(),crate/'src/capture.rs')

def scope():
    # Only change test scratch roots. The Rust source, expectations and
    # assertions in the test targets are unchanged.
    observe()
    redirect=Path('oracle/paths.rs').read_text()
    for root,entry,name in [(crate,'lib','exact-studio'),(crate/'server','main','exact-studio-server')]:
        lib=entry=='lib'
        body=redirect+f'\n#[path="{entry}.rs"] mod original;\n'+('pub use original::*;\n' if lib else 'fn main() {}\n')
        install(body,root/'src/scoped.rs')
        manifest=(Path(env['RUST_TREE'])/root.relative_to(tree)/'Cargo.toml').read_text()
        if lib: manifest+='\n[lib]\npath = "src/scoped.rs"\n'
        else:
            manifest=manifest.replace('[package]','[package]\nautobins = false')
            manifest+='\n[[bin]]\nname = "exact-studio-server"\npath = "src/scoped.rs"\n'
        install(manifest,root/'Cargo.toml')

def rust_tests(trace,stock=False):
    pkgs=['-p','exact-studio']
    if not stock: pkgs+=['-p','exact-studio-server']
    output=compiled('test',*pkgs,'--tests','--no-run','--message-format=json')
    binaries={}
    for line in output.splitlines():
        if not line.startswith('{'): continue
        event=json.loads(line)
        if event.get('reason')=='compiler-message' and event['message']['level']=='error':
            raise RuntimeError(event['message']['rendered'])
        if event.get('executable') and event['profile']['test']:
            binaries[event['target']['name']]=event['executable']
    assert set(binaries)==({'exact_studio'} if stock else {'exact_studio','exact-studio-server','canvas'}),binaries
    public=work/('stock.tsv' if stock else 'port.tsv')
    public.unlink(missing_ok=True)
    # The session's Unix listener temporarily appends PID and nanoseconds
    # to exact-sock-<16 hex>. Keep this below Darwin's 104-byte limit.
    short=target/'st'
    short.mkdir(exist_ok=True)
    parent=short if len(os.fsencode(short))<=54 else Path('.')
    failures=[]
    section['failed_cases']={}
    for name,exe in sorted(binaries.items()):
        log=trace.with_name(name+'.log')
        try:
            result=run(exe,'--test-threads=1',cwd=short,
                       extra=dict(isolated(log),STUDIO_PUBLIC=str(public),TMPDIR=str(parent)))
            (work/(name+'.out')).write_text(result)
            passed=re.findall(r'test (\S+) \.\.\. ok',result)
            assert len(passed)>0 and f'ok. {len(passed)} passed; 0 failed' in result
            calls=log.read_text().count('\n') if log.exists() else 0
            if not stock and name!='canvas': assert calls>0
            section[name]=dict(passed=len(passed),cases=passed,abi_calls=calls)
            if calls:
                with trace.open('a') as dst: dst.write(log.read_text())
        except Exception as error:
            section['failed_cases'][name]=re.findall(r'test (\S+) \.\.\. FAILED', (work/'last.log').read_text())
            failures.append(f'{name} {error}')
    if failures: raise RuntimeError('\n'.join(failures))
    rows=public.read_text().splitlines()
    assert {line.split('\t')[0] for line in rows}==set(section['exact_studio']['cases'])
    section['board_operations']=len(rows)
    # Read can observe different intermediate completion sets. All
    # scheduled results still go through the unchanged race assertions.
    stable=[line for line in rows if not line.split('\t')[1].startswith(('Read','Tick'))]
    section['synchronous_operations']=len(stable)
    section['synchronous_sha256']=hashlib.sha256(('\n'.join(stable)+'\n').encode()).hexdigest()
    recorded=Path('oracle/board-cases.tsv').read_text().splitlines()
    assert stable==[line for line in recorded if not line.split('\t')[1].startswith(('Read','Tick'))], 'board vector drift'
    return stable

def audit_calls(trace):
    # The observer writes a row only after a generated binding returned.
    # For board calls, count starts separately from effect completions.
    entries=dict.fromkeys(('new','call','worker','text'),0)
    operations=dict.fromkeys(('declare','select','deselect','input','edit','tick','read','drop'),0)
    for row in trace.read_text().splitlines():
        tag,args,_,before,_,_=json.loads(row)
        entries[tuple(entries)[tag]]+=1
        if tag==1 and (before[0]<10 or before[0]>=100):
            assert 1<=args[0]<=len(operations)
            operations[tuple(operations)[args[0]-1]]+=1
    assert all(entries.values()) and all(operations.values()), (entries,operations)
    section.update(entries=entries,operations_entered=operations)

def check_bypasses(expected):
    entries=bypass.seed(crate,abi)
    assert len(set(entries))==len(entries)==11
    compiled('rustc','-p','exact-studio','--example','skips','--','-L',abi,'-lstatic=port')
    exe=target/'debug/examples/skips'
    assert run(exe,extra=isolated())==expected
    assert run(exe,extra=dict(isolated(),STUDIO_WINDOWS='1'))==expected
    section['commands'][-1]='STUDIO_WINDOWS=1 '+section['commands'][-1]
    section['forced_windows']=True
    carrier=run(exe,'carrier',extra=isolated())
    snapshot('carrier-vectors.lsrk',carrier)
    section['verdicts']=carrier.count('test_carrier_verdict_')
    assert section['verdicts']==22
    for name in entries:
        flags=isolated()
        if name in challenge.WINDOWS: flags.update(STUDIO_WINDOWS='1')
        p=subprocess.run([exe],env=dict(env,**flags,STUDIO_SKIP=name),
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        if name=='new':
            assert p.returncode!=0 and 'seed' in p.stdout, name
        else:
            assert p.returncode==0 and p.stdout!=expected, name
        section.setdefault('skip_refused',[]).append(name)
        section['commands'].append(('STUDIO_WINDOWS=1 ' if name in challenge.WINDOWS else '')+'STUDIO_SKIP='+name+' $CARGO_TARGET_DIR/debug/examples/skips')

    # An observed call alone cannot distinguish a dead result. Change
    # the actual returned effect or bytes, then mask it with stock Rust.
    for name in entries:
        hit=tmp/'board.hit'
        for masked in [False,True]:
            hit.unlink(missing_ok=True)
            flags=dict(isolated(),STUDIO_ALTER=name,STUDIO_HIT=str(hit))
            if name in challenge.WINDOWS: flags.update(STUDIO_WINDOWS='1')
            if masked: flags.update(STUDIO_MASK='1')
            got=run(exe,extra=flags)
            assert hit.read_text()==name and (got==expected)==masked,name
            section['commands'][-1]=('STUDIO_WINDOWS=1 ' if name in challenge.WINDOWS else '')+('STUDIO_MASK=1 ' if masked else '')+'STUDIO_ALTER='+name+' STUDIO_HIT=$TEMP/board.hit '+section['commands'][-1]
        section.setdefault('masked_refused',[]).append(name)

def generate():
    install(Path('oracle/manifests.rs').read_text(),crate/'server/examples/manifests.rs')
    compiled('rustc','-p','exact-studio-server','--example','manifests','--','-Copt-level=3','-L',abi,'-lstatic=port')
    n,selected,keys,valid=map(int,run(target/'debug/examples/manifests').split())
    assert min(n,keys)>=1000000
    section.update(manifests=n,selected=selected,revision_keys=keys,canonical=valid)

def bench():
    prepare()
    adapter(False)
    install(Path('oracle/bench.rs').read_text(),crate/'examples/bench.rs')
    compiled('rustc','-p','exact-studio','--example','bench','--','-Copt-level=3','-Cdebug-assertions=no','-Coverflow-checks=no','-L',abi,'-lstatic=port')
    with (work/'samples').open('w') as output:
        child=subprocess.Popen([target/'debug/examples/bench'],stdout=output)
        _,status,usage=os.wait4(child.pid,0)
        child.returncode=os.waitstatus_to_exitcode(status)
        assert not child.returncode
    rss=usage.ru_maxrss//(1024 if sys.platform=='darwin' else 1)
    rows=(work/'samples').read_text()+f'peak_RSS_KiB,{rss}\n'
    (work/'bench.csv').write_text(rows)
    print(rows)

def check_canvas_seeds():
    predicates=Path('oracle/canvas.lsrk').read_text()
    cases=Path('oracle/observations.lsrk').read_text()
    for row in Path('oracle/canvas-seeds.tsv').read_text().splitlines():
        old,new=row.split('\t')
        assert predicates.count(old)==1
        bad=replay_file(tmp,raw,predicates.replace(old,new)+cases)
        assert bad>0,old
        section.setdefault('canvas_rejected',[]).append([old,new,bad])

def main():
    global section
    report['rustc']=run('rustc','--version').strip()
    section=report['rung1']={}
    build()
    if mode==['build']: return
    if mode==['bench']: return bench()
    section=report['rung2']={}
    section['sweeps']=receipts.verify(env['K_PIN'])
    names=prepare()
    expected=clients()
    snapshot('server-vectors.lsrk',server.probe(crate,abi,target,compiled,install,isolated,run,section))
    snapshot('vectors.lsrk',expected[0])
    snapshot('answers.txt',expected[1])
    section['operations']=expected[1].count('\t')-expected[1].count('host\t')
    section['scripts']=expected[1].count('host\t')
    compiled('build','-p','exact-studio-server','--example','harvest')
    cv=canvas.vectors(run(target/'debug/examples/harvest',extra=isolated()),names)
    snapshot('observations.lsrk',cv)
    section['canvas_cases']=len(names)
    section=report['reference']={}
    try:
        stable=rust_tests(tmp/'stock.log',True)
    except RuntimeError as failure:
        section['failure']=str(failure)
        print(failure,flush=True)
        stable=None
    section=report['rung2']
    adapter(True)
    trace=tmp/'oracle.log'
    actual=clients(trace)
    (work/'actual.txt').write_text(actual[1])
    assert expected==actual,work/'actual.txt'
    audit_calls(trace)
    packed,n=pack(trace,'script')
    section['distinct_abi_steps']=n
    snapshot('cases.lsrk',packed)
    generate()
    check_bypasses(expected[1])
    for group in [section,section['server']]:
        assert group['skip_refused']==group['masked_refused']
    section['controls']=dict(entries=len(section['skip_refused'])+len(section['server']['skip_refused']),
                             skips=len(section['skip_refused'])+len(section['server']['skip_refused']),
                             substitutions=len(section['masked_refused'])+len(section['server']['masked_refused']))
    test=suite('suite',tests()+'\n'+http_tests())
    archive=suite('archive',Path('oracle/replay.lsrk').read_text()+Path('oracle/integrated.lsrk').read_text())
    section=report['wasm32']={}
    wasm(test)
    section=report['wasm32_archive']={}
    wasm(archive,'archive')
    section=report['rung3']={}
    live=tmp/'live.log'
    try:
        observed=rust_tests(live)
        server.integrated(crate,target,tmp,compiled,install,isolated,run,section)
        if stable is not None:
            assert observed==stable, 'public synchronous transcript mismatch'
            section['compared']=len(stable)
    except RuntimeError as failure:
        section['failure']=str(failure)
        print(failure,flush=True)
    stock_fail=set(report['reference'].get('failed_cases',{}).get('exact_studio',[]))
    port_fail=set(section.get('failed_cases',{}).get('exact_studio',[]))
    report['board_failures']=dict(stock=sorted(stock_fail),port=sorted(port_fail),
                                  new=sorted(port_fail-stock_fail),both=sorted(port_fail & stock_fail))
    if live.exists():
        harvested,n=pack(live,'integrated')
        section['distinct_abi_steps']=n
        if 'failure' not in section: audit_calls(live)
        suite('live',Path('oracle/replay.lsrk').read_text()+harvested)
    section=report['rung2']
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        old,new=(x.replace(r'\n','\n').replace(r'\t','\t') for x in row.split('\t'))
        assert raw.count(old)==1,old
        bad=replay_file(tmp,raw.replace(old,new),http_tests() if old in Path("server.lsrk").read_text() else tests(False))
        assert bad>0,old
        section.setdefault('rejected',[]).append([old,new,bad])

    check_canvas_seeds()
    section['manual_sha256']=receipts.manual(env['K_PIN'],raw)
    errors=[report[k]['failure'] for k in ('reference','rung3') if 'failure' in report[k]]
    if errors:
        section=report['integration']={}
        raise RuntimeError('\n'.join(errors))
    assert report['rung3']['live']['passed']>0
    assert hashlib.sha256(Path(laser).read_bytes()).hexdigest()==report['compiler_sha256'], 'compiler changed during check'

if mode==['replay-server']:
    sys.exit(int(replay_file(tmp,raw,http_tests())!=0))
if mode==['replay']:
    sys.exit(int(replay_file(tmp,raw,tests(False)+'\n'+http_tests()+'\n'+Path('oracle/integrated.lsrk').read_text())!=0))
if mode not in ([],['build'],['bench']): sys.exit('usage: ./check.sh [build|replay|replay-server|bench]')
try:
    main()
except Exception as exc:
    section['failure']=str(exc)
    raise
finally:
    if not mode:
        (work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
        print(work/'evidence.json')
