import csv, hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'lo_process'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
if not __debug__ or mode not in ('check','build','bench','integration','fault','harvest','joined','generate','bypass','repro','overflow'):
    raise RuntimeError('Expected enabled assertions and a supported check mode')
vectors = Path('oracle/vectors.json')
def module():
    paths = [Path(name) for listing in ('order','services')
             for name in Path(listing).read_text().splitlines()]
    imports = {}
    body = []
    for path in paths:
        for line in path.read_text().splitlines():
            match = re.fullmatch(r'from "([^"]+)" import (.+)',line)
            if not match:
                body.append(line)
                continue
            filename,names=match.groups()
            if filename not in {p.name for p in paths}:
                imports.setdefault(filename,{}).update(dict.fromkeys(names.split(', ')))
    lines=[f'from "{name}" import '+', '.join(symbols) for name,symbols in imports.items()]
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)', '\n'.join(body), re.M)
    assert len(set(names))==len(names), 'duplicate joined name'
    return '\n'.join(lines+body)+"\n"

source=module()
if mode=='repro':
    for name in ['holder','config']:
        source+=Path('repro/'+name+'.lsrk').read_text()
cargo = ['cargo','test','--offline','--locked','-p','exact-loop','--lib','--']
filters = ['process::tests::','tests::environment::','lock_excludes_second_writer',
           'expired_lease_refuses_landing','--test-threads=1']

def run(cmd, cwd=root, fail=False, **env):
    p = subprocess.run(cmd, cwd=cwd, env=dict(os.environ,**env),
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if bool(p.returncode) != fail:
        print(p.stdout,flush=True)
        raise RuntimeError(str(cmd))
    return p.stdout

def overlay(kind):
    dest = work/kind
    dest.mkdir(exist_ok=True)
    for p in tree.iterdir():
        if p.name not in ('.git','target','loop') and not (dest/p.name).is_symlink():
            (dest/p.name).symlink_to(p)
    if (dest/'loop').exists():
        shutil.rmtree(dest/'loop')
    shutil.copytree(tree/'loop',dest/'loop',symlinks=True)
    return dest

def capture():
    dest = overlay('capture')
    with (dest/'loop/src/process.rs').open('a') as f:
        f.write('\n'+Path('oracle/capture.rs').read_text())
    import bypass
    bypass.witness(dest/'loop/src')
    cmd = cargo + ['process::lo_process_vectors','process::lo_entry_witness','--exact','--test-threads=1']
    log = run(cmd,dest,CARGO_TARGET_DIR=str(work/'rust-capture'), LO_VECTORS=str(work/'fresh.json'))
    cases=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
    assert set(cases)==set(cmd[len(cargo):len(cargo)+2])
    fresh = json.loads((work/'fresh.json').read_text())
    assert len(fresh)>=200
    if mode=='harvest':
        vectors.write_text(''.join(json.dumps(r)+'\n' for r in fresh))
    assert fresh==rows(), 'Rust answers changed'
    return dict(command=' '.join(cmd),vectors=len(fresh),cases=cases)

def rows():
    return [json.loads(line) for line in vectors.read_text().splitlines()]

def literal(s):
    return 'b"'+''.join('\\x%02x'%b for b in (s.encode() if isinstance(s,str) else s))+'"'

def tests():
    lines=[]
    for i,(kind,s,*v) in enumerate(rows()):
        if kind=='failure':
            lines.append(f'\tif not lo_process_test_failure(code: {v[0]}, text: {literal(s)}): return {i+1}')
            continue
        if kind=='config_error':
            lines.append(f'\tif not lo_process_test_config_error(doc: {literal(bytes(s))}, expected: {literal(v[0])}): return {i+1}')
            continue
        if kind=='roots':
            wire=len(s.encode()).to_bytes(8,'little')+bytes(8)+s.encode()
            lines.append(f'\tif not lo_process_test_roots(input: {literal(wire)}, paths: {literal(v[0])}): return {i+1}')
            continue
        if kind=='holder_error':
            lines.append(f'\tif not lo_process_test_holder_error(src: {literal(s)}, expected: {literal(v[0])}): return {i+1}')
            continue
        if kind=='holder_path':
            parent,path=v
            wire=bytes(24)+s.encode()
            valid=str(parent is not None).lower()
            lines.append(f'\tif not lo_process_test_holder_path(input: {literal(wire)}, parent: {literal(parent or "")}, path: {literal(path)}, valid: {valid}): return {i+1}')
            continue
        if kind=='lease':
            path,seconds,expiry,payload,live=v
            wire=seconds.to_bytes(8,'little')+bytes(8)+(7).to_bytes(8,'little')+s.encode()
            lines.append(f'\tif lo_process_test_lease(input: {literal(wire)}, path: {literal(path)}, json: {literal(payload)}, expiry: {expiry}, live: {str(live).lower()})!=0: return {i+1}')
            continue
        if kind=='fixture':
            lines.append(f'\tif not lo_process_test_fixture(mask: {v[0]}, mode: {v[1]}, size: {v[2]}, visits: {v[3]}, expected: {v[4]}): return {i+1}')
            continue
        if kind=='shell':
            lines.append(f'\tif not lo_process_test_shell(script: {literal(s)}, args: {literal(v[0])}, log: {literal(v[1])}, expected: {literal(v[3])}, ok: {str(v[2]).lower()}): return {i+1}')
            continue
        if kind=='channel':
            wanted=v[0] if isinstance(v[0],str) else ''
            length=len(wanted.encode()) if isinstance(v[0],str) else v[0]
            lines.append(f'\tif not lo_process_test_channel(doc: {literal(s)}, expected: {literal(wanted)}, result: {length}): return {i+1}')
            continue
        if kind=='io':
            lines.append(f'\tif not lo_process_test_error(msg: {literal(s)}, expected: {literal(v[0])}): return {i+1}')
            continue
        if kind=='config':
            lines.append(f'\tif lo_process_test_config(doc: {literal(s)}, expected: {literal(v[2])}, child: {str(v[0]).lower()}, err: {v[1]})!=0: return {i+1}')
            continue
        if kind=='lossy':
            lines.append(f'\tif not lo_process_test_lossy(src: {literal(bytes(v[0]))}, expected: {literal(v[1])}): return {i+1}')
            continue
        if kind=='run':
            merged,lossy,stop,expire,seen,out=v
            inp=int(merged).to_bytes(8,'little')+int(lossy).to_bytes(8,'little')
            code,timeout,ok,msg,err=0,False,False,'',0
            if isinstance(out,str):
                err={'pending':108,'budget-exceeded: no time to start a command':106,'helper output is not UTF-8':131}[out]
            else:
                ok,timeout,code,msg=out
            if err in (106,131):
                lines.append(f'\tif not lo_process_test_failure(code: {err}, text: {literal(out)}): return {i+1}')
            stdout=bytes(seen or [])
            stderr=b''
            if not merged and code==7:
                assert stdout==b'outerr'
                stdout,stderr=stdout[:3],stdout[3:]
            lines.append(f'\tif lo_process_test_run(input: {literal(inp)}, stdout: {literal(stdout)}, stderr: {literal(stderr)}, expected: {literal(msg)}, stop_at: {stop}, expire_at: {expire}, refused: {err}, code: {code or 0}, timed: {int(timeout)}, success: {int(ok)}, observed: {str(seen is not None).lower()})!=0: return {i+1}')
            continue
        if kind=='pid':
            expr=f'lo_process_pid({literal(s)})'
        elif kind=='busy':
            lines.append(f'\tif not lo_process_test_busy(data: {literal(s)}, expected: {literal(v[0])}): return {i+1}')
            continue
        elif kind=='saturate':
            expr='lo_process_add(a: 20, b: 0xffffffffffffffff)'
        elif kind=='scrub':
            expr=f'lo_process_scrubbed({literal(s)})'
        elif kind=='reason':
            expr=f'lo_process_reason({literal(s)})'
        else:
            assert kind=='tail'
            expr=f'lo_process_tail(s: {literal(s)}, limit: {v[0]})'
        lines.append(f'\tif {expr}!={str(v[-1]).lower()}: return {i+1}')
    return '\n'.join('pub fn test_lo_process_rows_%s() -> u32:\n'%i+
        '\n'.join(lines[i:i+24])+'\n\treturn 0\n' for i in range(0,len(lines),24))

def check_entry(report,path):
    assert report['test_report_version']==2 and report['entry_errors']==0,report
    entry,=report['entries']
    assert Path(entry['path']).name==path and entry['status']=='complete',entry
    assert entry['tests'] and all(t['status'] in ('passed','failed') for t in entry['tests'])
    assert len(entry['tests'])==report['passed']+report['failed']

def exercise(src,fail=False,fixture=None):
    pieces=['from "digest.lsrk" import base_sha256',src]
    pieces.append(fixture or Path('oracle/fixture.lsrk').read_text())
    pieces.extend(p.read_text() for p in sorted(Path('oracle').glob('*_tests.lsrk')))
    pieces.append(tests())
    (d/'replay.lsrk').write_text('\n'.join(pieces))
    cmd=[laser,'test','replay.lsrk','--json']
    result=json.loads(run(cmd,d,fail))
    check_entry(result,'replay.lsrk')
    if fail:
        assert result['failed']>0 and not result['ok'] and len(result['arms'])==3
        return result['failures']
    else:
        assert result['ok'] and result['passed'] and len(result['arms'])==3
    return dict(command='laser '+' '.join(cmd[1:]),passed=result['passed'],arms=result['arms'])

def build():
    (d/'process.lsrk').write_text(source)
    info={}
    for name,opts in [('native',['--emit-abi','abi','--static-lib','libprocess.a']),
                      ('wasm',['--target=wasm32','-o','process.wasm'])]:
        cmd=[laser,'build','process.lsrk','--release','--lean',*opts,'--json']
        report=json.loads(run(cmd,d))
        assert report['ok'] and report['verification_mode']=='lean4'
        info[name]=dict(command='laser '+' '.join(cmd[1:]),approved=report['lean_approved'],
                        residual=report['lean_total']-report['lean_approved'])
    cmd=[laser,'build','digest.lsrk','--release','--lean','--emit-abi','digest_abi','--static-lib','libdigest.a','--json']
    report=json.loads(run(cmd,d))
    assert report['ok'] and report['verification_mode']=='lean4'
    info['digest']=dict(command='laser '+' '.join(cmd[1:]),approved=report['lean_approved'],
                        residual=report['lean_total']-report['lean_approved'])
    shutil.copy('oracle/fixture.lsrk',d)
    cmd=[laser,'build','fixture.lsrk','--release','--lean','--emit-abi','fixture_abi','--static-lib','libfixture.a','--json']
    report=json.loads(run(cmd,d))
    assert report['ok'] and report['verification_mode']=='lean4'
    info['fixture']=dict(command='laser '+' '.join(cmd[1:]),approved=report['lean_approved'],
                         residual=report['lean_total']-report['lean_approved'])
    return info

def overflow():
    body=(tree/'loop/src/process.rs').read_text()
    micros,=[line.strip() for line in body.splitlines() if 'let micros = ' in line]
    template=Path('oracle/overflow.rs').read_text()
    (d/'probe.rs').write_text(template.replace('// PINNED_MICROS',micros).replace(
        '// ADAPTER',Path('oracle/adapter/usage.rs').read_text()))
    results=[]
    for checked in ('on','off'):
        for debug in ('off','on'):
            cmd=['rustc','--edition=2021','-O','probe.rs','-L','.','-lstatic=process',
                 '-C','overflow-checks='+checked,'-C','debug-assertions='+debug]
            run(cmd,d)
            cases,panics=map(int,run(['./probe'],d).split())
            assert cases and (0<panics<cases if checked=='on' else panics==0)
            results.append(dict(command=' '.join(cmd)+' && ./probe',cases=cases,panics=panics))
    return results

def bench():
    build()
    body=(tree/'loop/src/process.rs').read_text()
    start=body.index('pub(crate) fn scrubbed')
    (d/'scrub.rs').write_text(body[start:body.index('\n}',start)+2])
    (d/'names').write_text(''.join(r[1]+'\n' for r in rows() if r[0]=='scrub'))
    shutil.copy('oracle/bench.rs',d)
    run(['rustc','--edition=2021','-O','bench.rs','-L','.','-lstatic=process'],d)
    lines=['pair,engine,positive,elapsed_ns,peak_rss_bytes']
    for i in range(7):
        for engine in (('rust','k') if i%2==0 else ('k','rust')):
            mac=platform.system()=='Darwin'
            cmd=['/usr/bin/time']+(['-l'] if mac else ['-f','%M maximum resident set size'])
            output=run(cmd+['./bench',engine],d)
            count,ns=output.splitlines()[0].split()
            assert int(count)==20000*sum(r[-1] for r in rows() if r[0]=='scrub')
            rss=int(re.search(r'(\d+)\s+maximum resident set size',output)[1])*(1 if mac else 1024)
            lines.append(f'{i},{engine},{count},{ns},{rss}')
    data='\n'.join(lines)+'\n'
    print(data)
    Path('oracle/bench.csv').write_text(data)

def bind_reference(name):
    dest=overlay(name)
    src=dest/'loop/src'
    shutil.copy(d/'abi/process.rs',src/'lo_generated_k.rs')
    shutil.copy(d/'libprocess.a',dest/'loop')
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod lo_generated_k;\n')
    build=dest/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','fn main() {\n'
        '    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());\n'
        '    println!("cargo:rustc-link-lib=static=process");'))
    return src

def repro():
    src=bind_reference('diagnostics')
    with (src/'lease.rs').open('a') as f:
        f.write('\n'+Path('repro/compare.rs').read_text())
    output=run(cargo+['lease::lo_repro_diagnostics','--exact','--nocapture'],src.parent.parent,
               CARGO_TARGET_DIR=str(work/'rust-diagnostics'))
    assert '1 passed' in output
    print(output[output.index('Holder Rust'):output.index('test lease::lo_repro')].strip())

def generated():
    src=bind_reference('generated')
    dest=src.parent.parent
    files={'lease':'holder','process':'process'}
    for module,kind in files.items():
        extra=Path('oracle/'+kind+'_cases.rs').read_text()
        if kind=='process':
            rust=(src/'process.rs').read_text()
            begin=rust.index('let named = |item:')
            end=rust.index('.ok_or_else(|| refusal(',begin)
            extra=extra.replace('// PINNED_NAMED',rust[begin:end].rstrip()+';')
            begin=rust.index('let mut args = vec!["rustup"')
            end=rust.index('let cargo = capture',begin)
            extra=extra.replace('// PINNED_ARGS',rust[begin:end])
            micros,=[line.strip() for line in rust.splitlines() if 'let micros = ' in line]
            extra=extra.replace('// PINNED_MICROS',micros)
        with (src/(module+'.rs')).open('a') as f:
            f.write('\n'+extra)
    cmd=cargo+['lo_generated_', '--test-threads=1']
    env={'LO_'+kind.upper():str(d/(kind+'.json')) for kind in files.values()}
    output=run(cmd,dest,CARGO_TARGET_DIR=str(work/'generated-target'),
               CARGO_PROFILE_TEST_OPT_LEVEL='2',**env)
    counts={}
    for kind in files.values():
        counts[kind]=json.loads((d/(kind+'.json')).read_text())
        for key,value in counts[kind].items():
            if key=='first_difference' and value: print(value,flush=True)
        print(kind,counts[kind],flush=True)
    holder=counts['holder']
    process=counts['process']
    assert holder['messages']==holder['paths']
    assert holder['paths']>=1_000_000 and 0<holder['no_parent']<holder['paths']
    assert holder['documents']==holder['accepted']+holder['refused']>=2_000_000
    assert holder['fuzzed']-holder['exhaustive_edits']>=1_000_000 and holder['exhaustive_edits']>0
    assert process['checks'] and min(process['checks'].values())>=1_000_000
    ok=not holder['message_differences'] and not process['mismatches']
    total=sum(process['checks'].values())+holder['paths']+holder['messages']+holder['documents']
    return dict(passed=ok,comparisons=total,command=' '.join(cmd),tests=len(re.findall(r'^test .+ \.\.\. ok$',output,re.M)),results=counts)

def negative_controls():
    import adapter,bypass
    dest=overlay('negative')
    adapter.install(dest,d)
    src=dest/'loop/src'
    labels=bypass.inject(src)
    bypass.witness(src)
    command=cargo[:-1]+['--no-run','--message-format=json']
    targets=run(command,dest,CARGO_TARGET_DIR=str(work/'rust-adapter'))
    binary=next(row['executable'] for row in map(json.loads,(line for line in targets.splitlines()
        if line.startswith('{'))) if row.get('executable') and row['target']['name']=='exact_loop')
    trial=[binary,'process::lo_entry_witness','--exact','--nocapture']
    assert '1 passed' in run(trial,dest,LO_SKIP_ENTRY='')
    refused=[]
    for label in labels:
        result=run(trial,dest,True,LO_SKIP_ENTRY=label)
        if 'SKIPPED '+label not in result or '1 failed' not in result:
            print(result[-1200:])
            raise RuntimeError('inconclusive bypass '+label)
        refused.append(label)
        print('refused bypass',label,flush=True)
    # Unmodified crate tests under K's Output row and under a fixed success
    # row. The seven process tests assert no Output field; the budget tests
    # of loop/src/tests/budgets.rs read success, timed_out and code of runs
    # made through the adapter. Each must pass with K and the control must
    # fail at least one of them.
    budget=['tests::budgets::'+n for n in ('a_build_at_its_allowance_keeps_its_natural_status_and_charges_overshoot',
        'a_build_timeout_names_the_shared_allowance_and_unreached_test_phase',
        'a_wall_bound_stop_retains_the_childs_last_line','failed_record_retention_removes_the_oldest_record')]
    def failed(names,env):
        cmd=[binary,*names,'--test-threads=1']+(['--exact'] if len(names)>1 else [])
        p=subprocess.run(cmd,cwd=dest,env=dict(os.environ,LO_SKIP_ENTRY=env),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        result=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',p.stdout,re.M))
        assert result, p.stdout[-1500:]
        return {k for k,v in result.items() if v=='FAILED'},len(result)
    base,count=failed(budget,'')
    if base or count!=len(budget): raise RuntimeError('budget tests fail with K '+str(sorted(base)))
    fixed,_=failed(budget,'output_row')
    if not fixed: raise RuntimeError('fixed Output row not refused by the budget tests')
    pbase,pcount=failed(['process::tests::'],'')
    pfixed,_=failed(['process::tests::'],'output_row')
    original=dict(budget_tests=len(budget),output_row_failed=sorted(fixed),process_tests=pcount,
                  process_failed_with_k=sorted(pbase),process_failed_under_output_row=sorted(pfixed))
    print('original tests under output_row',original,flush=True)
    return dict(command=' '.join(command),witness=' '.join(trial[1:]),entries=len(labels),refused_count=len(refused),refused=refused,original=original)

def integration():
    import adapter
    dest=overlay('adapter')
    adapter.install(dest,d)
    cmd=cargo+filters
    logs={}
    for kind,cwd in [('adapter',dest),('stock',tree)]:
        for name in ['src/process_tests.rs','src/tests/environment.rs','tests/support/mod.rs']:
            assert (cwd/'loop'/name).read_bytes()==(tree/'loop'/name).read_bytes()
        env=dict(os.environ)
        if kind=='adapter': env['CARGO_TARGET_DIR']=str(work/'rust-adapter')
        p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,env=env)
        (work/(kind+'.log')).write_text(p.stdout)
        names=dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)$',p.stdout,re.M))
        if not names or any(not any(f in n for n in names) for f in filters[:-1]):
            print(p.stdout[-3500:])
            raise RuntimeError(kind+' missing tests')
        logs[kind]=dict(cases=names,passed=sum(v=='ok' for v in names.values()),exit=p.returncode,
                        failed=[k for k,v in names.items() if v=='FAILED'])
        print(kind,logs[kind],flush=True)
        if p.returncode:
            output=p.stdout[p.stdout.index('failures:'):]
            print(output[:1400],flush=True)
            logs[kind]['output']=re.sub(r'\(\d{5,}\)', '(thread)',output[:1400])
    assert logs['stock']['cases'].keys()==logs['adapter']['cases'].keys()
    for log in logs.values():
        assert log['passed'] and (log['exit']==101 if log['failed'] else log['exit']==0),log
    matched=logs['stock']['cases']==logs['adapter']['cases']
    meta=['cargo','metadata','--offline','--locked','--no-deps','--format-version','1']
    packages=next(json.loads(line)['packages'] for line in run(meta,tree).splitlines() if line.startswith('{'))
    dependents=[pkg['name'] for pkg in packages
                if any(dep['name']=='exact-loop' for dep in pkg['dependencies'])]
    return dict(command=' '.join(cmd),tests=logs,matched_stock=matched,established=False,
                metadata=' '.join(meta),dependents=dependents)

def joined_probe():
    sys.path.insert(0,str(root.parent/'oracle'))
    import joined
    (d/'nested.lsrk').write_text(source)
    os.chdir(root.parent)
    try:
        joined.base_module(d)
        hooks={}
        for group in ('schedule','process','units'):
            paths=joined.sources(group)
            hooks[group]=joined.group_source(d,group,paths)
        result=joined.probe(d,hooks)
    finally:
        os.chdir(root)
    for name,abi,lib,prefix in [('combined','mainabi','loop',[]),
                                ('nested','nestedabi','nested',['--symbol-prefix','nested_']),
                                ('digest','hashabi','digest',[])]:
        cmd=[laser,'build',name+'.lsrk','--release','--lean',*prefix,
             '--static-lib','lib'+lib+'.a','--emit-abi',abi,'--json']
        build=json.loads(run(cmd,d))
        assert build['ok'] and build['verification_mode']=='lean4'
        result[name]=dict(command='laser '+' '.join(cmd[1:]),approved=build['lean_approved'],
                          residual=build['lean_total']-build['lean_approved'])
    cmd=[laser,'build','combined.lsrk','--release','--lean','--target=wasm32','-o','loop.wasm','--json']
    build=json.loads(run(cmd,d))
    assert build['ok'] and build['verification_mode']=='lean4'
    result['wasm']=dict(command='laser '+' '.join(cmd[1:]),approved=build['lean_approved'],
                        residual=build['lean_total']-build['lean_approved'])
    replay=json.loads(run([laser,'test','combined.lsrk','--json'],d))
    check_entry(replay,'combined.lsrk')
    assert replay['ok'] and replay['passed'] and len(replay['arms'])==3
    result['test']=dict(command='laser test combined.lsrk --json',passed=replay['passed'],arms=replay['arms'])
    run(['node','../oracle/records.js',d/'loop.wasm'])
    result['records_command']='node ../oracle/records.js loop.wasm'
    for name,script in [('process','oracle/wasm.js'),('text','../oracle/process.js')]:
        result[name]=int(run(['node',script,d/'loop.wasm',vectors]))
    template=Path('oracle/joined_probe.rs').read_text()
    body=Path('oracle/adapter/configuration.rs').read_text()
    (d/'probe.rs').write_text(template.replace('// DRIVER',body))
    run(['rustc','--edition=2021','-O','probe.rs','-L','.','-lstatic=loop',
         '-lstatic=nested','-lstatic=digest'],d)
    result['probe']=run(['./probe'],d).strip()
    print(json.dumps(result,indent=2))

def main():
    shutil.copy('../types.lsrk',d)
    shutil.copy('../shared/process_output.lsrk',d)
    shutil.copy('vendor/base/digest.lsrk',d)
    shutil.copy('vendor/base/text.lsrk',d)
    if mode=='build':
        print(json.dumps(build(),indent=2))
        return

    if mode=='overflow':
        build()
        print(json.dumps(overflow()))
        return
    if mode=='repro':
        build()
        return repro()
    if mode=='bypass':
        build()
        return negative_controls()
    if mode=='generate':
        build()
        if not generated()['passed']: raise SystemExit(1)
        return
    if mode=='joined': return joined_probe()
    if mode=='integration':
        build()
        result=integration()
        if not result['matched_stock']: raise SystemExit(1)
        return
    if mode=='bench': return bench()
    if mode=='fault':
        print(json.dumps(exercise(source)))
        return
    base=Path('vendor/base')
    assert Path('vendor/toml/diagnostic.lsrk').read_bytes()==Path('../../base/toml/diagnostic.lsrk').read_bytes()
    version=(base/'SNAPSHOT').read_text().strip()
    snapshot=Path('../../base/snapshot')/version
    snapshot=max(path for path in snapshot.parent.iterdir() if path.name.isdigit())
    version=snapshot.name
    print('vendor/toml/diagnostic.lsrk matches base/toml/diagnostic.lsrk',flush=True)
    for path in sorted(base.rglob('*.lsrk')):
        assert path.read_bytes()==(snapshot/path.relative_to(base)).read_bytes(),path
        print(path,'snapshot',version,flush=True)
    with Path('coverage.csv').open() as stream:
        inventory=list(csv.DictReader(stream))
    assert len(inventory)==len({r['rust_path'] for r in inventory})==5
    for ledger in [Path('../coverage.csv'),*Path('..').glob('*/coverage.csv')]:
        if ledger.resolve()!=Path('coverage.csv').resolve():
            with ledger.open() as stream:
                other={row['rust_path'] for row in csv.DictReader(stream)}
            assert not other.intersection(row['rust_path'] for row in inventory), ledger
    for row in inventory:
        assert len((tree/row['rust_path']).read_bytes().splitlines())==int(row['rust_lines'])
    pin=run(['git','rev-parse','HEAD'],tree).strip() if (tree/'.git').exists() else os.environ['EXACT3_PIN']
    evidence.update(exact3=pin,laser=os.environ['K_PIN'],base=version,
                  source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                  vector_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),
                  host=platform.platform(),rustc=run(['rustc','--version']).strip(),passed=False)
    assert evidence['rustc'].split()[1] in (tree/'rust-toolchain.toml').read_text()
    run(['rustc','--edition=2021','-O','oracle/debug.rs','-o',d/'debug'])
    table=run([d/'debug']).encode()
    assert table==Path('debug_table.lsrk').read_bytes()
    evidence['debug_table_sha256']=hashlib.sha256(table).hexdigest()
    import sweeps
    evidence['sweeps']=sweeps.verify()
    assert evidence['sweeps'], 'no recorded mutation sweep'
    evidence['oracle']=capture()
    if mode=='harvest': return
    evidence['rung1']=build()
    evidence['overflow']=overflow()
    result=run(['node','oracle/wasm.js',d/'process.wasm',vectors])
    evidence['wasm']=dict(command='node oracle/wasm.js process.wasm oracle/vectors.json',comparisons=int(result))
    replay=exercise(source)
    faults=[('b"RUSTFLAGS"','b"RUSTFLAGx"'),('lo_output_budget(error: s): return 2','lo_output_budget(error: s): return 1'),('i>0 and left>0','i>0 and left>1'),('r[1]>=s[22]','r[1]>s[22]'),('s[28]=r[5]/1000','s[28]=r[5]/2000'),('at: as_u32(n), src: b"\\xef\\xbf\\xbd"','at: as_u32(n), src: b"\\xef\\xbf\\xbc"')]
    faults.extend([('pid>2147483647','pid>=2147483647'),('r[1]<s[20]','r[1]<=s[20]')])
    faults.extend([('tag: b"seen", start: pos','tag: b"Seen", start: pos')])
    faults.extend([('b"exact-watch-"','b"exact-watcH-"'),('b"sh\\x00-c\\x00"','b"sh\\x00-e\\x00"'),
                   ('b"channel"','b"chenNEl"'),('if phase==121: s[24]=2','if phase==121: s[24]=1')])
    faults.extend([('code: 45+i','code: 46+i'),('return 0x8000000000000000|','return 0|'),
                   ('s[6]=start+r[5]','s[6]=start+r[5]+1')])
    faults.append(('if code==48: return lo_process_message', 'if code==47: return lo_process_message'))
    # Keep the audit's nine edits in report order. The check runs each
    # edit independently against the same K tests as the control.
    audit=[
        ('if (s[i]&192)!=128: left-=1','if (s[i]&128)!=128: left-=1'),
        ('b"RUST_TEST_NOCAPTURE"): return true','b"RUST_TEST_NOCAPTURE"): return false'),
        ('key: b"interrupted")','key: b"interrupteD")'),
        ('if stem==parent: stem=end','if stem==parent: stem=stem'),
        ('s[22]=lo_process_add(a: r[1], b: s[20])','s[22]=r[1]+%s[20]'),
        ('col=0','col=1'),
        ('if i==0 and state[6]!=0:', 'if i==0 and state[6]>1:'),
        ('if sec<=18446744073:', 'if sec<18446744073:'),
        ('if input.len!=16 or input.read_u64_le(8)>=1000000000:',
         'if input.len!=16 or input.read_u64_le(8)>1000000000:'),
    ]
    review={
        'a2':('>=1000000000 or input.read_u64_le(16)>4294967295:', '>=1000000000 or input.read_u64_le(16)>=4294967295:'),
        'a3':('(width==2 and path[parent+1]==46)', '(width==2)'),
        'a7':('input.read_u64_le(8)>1:', 'input.read_u64_le(8)>2:'),
        'a9':('if i==0 and c==43: continue', 'if c==43: continue'),
        'sequence':('if src[extra]==93:', 'if src[extra]==94:'),
        'duplicate':('var pos=base_skip_ws(s: src, at: state[0])','var pos=state[0]'),
        'ignored_number':('if state[7]==19 and incomplete_number:', 'if state[7]==18 and incomplete_number:'),
        'ignored_comma':('if state[7]==32:', 'if state[7]==33:'),
        'ignored_escape':('for k in j..<j+6: copy[k]=32','for k in j..<j+6: copy[k]=src[k]'),
    }
    faults.extend(audit)
    faults.extend(review.values())
    findings={}
    for old,new in faults:
        print('mutating',old,flush=True)
        assert source.count(old)==1
        failures=exercise(source.replace(old,new,1),True)
        if (old,new) in audit or (old,new) in review.values():
            # An unavailable sanitizer or a compiler failure does not
            # demonstrate a refusal. Require a concrete failing test.
            assert any(f['o3_success'] and f['checked_success'] and f['pilot'].startswith('Ok(')
                       for f in failures), failures
            key=next((k for k,v in review.items() if v==(old,new)),None)
            findings[key or 'm'+str(audit.index((old,new))+1)]=failures
    fixture=Path('oracle/fixture.lsrk').read_text()
    fault=('visits+=2','visits+=3')
    assert fixture.count(fault[0])==1
    exercise(source,True,fixture.replace(*fault))
    evidence['rung2']=dict(replay=replay,refused=faults+[fault],audit=findings)
    save()
    evidence['generated']=generated()
    save()
    evidence['bypass']=negative_controls()
    save()
    evidence['rung3']=integration()
    evidence['passed']=evidence['generated']['passed'] and evidence['rung3']['matched_stock']
    print('Replay',replay,'mutations',len(faults)+1,flush=True)
    if not evidence['passed']:
        raise SystemExit(1)

def save():
    if mode=='check':
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

evidence={'passed':False}
if mode not in ('build','fault','joined'):
    tree=Path(os.environ['RUST_TREE']).resolve()
with tempfile.TemporaryDirectory(dir=work) as temp:
    d=Path(temp)
    try:
        main()
    except Exception as exc:
        evidence['failure']=str(exc).replace(str(work),'$BUILD').replace(laser,'laser')
        raise
    finally:
        save()
