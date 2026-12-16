"""Rebuild from the pinned sources. Only scratch copies are linked to the adapter."""
import fcntl
import os, platform, subprocess, sys, json, shlex, hashlib
from workspace import Path, prepare, shutil, re

from mutate import canonical, join, tests

mode = sys.argv[1:] or ['full']
if mode not in (['full'], ['bench'], ['k'], ['vectors']):
    sys.exit('usage: check.sh [full|bench|k|vectors]')
bench = mode == ['bench']
root = Path.cwd()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
os.environ['CARGO_TARGET_DIR'] = str(target)
scratch = target / 'module-audit'
scratch.mkdir(parents=True, exist_ok=True)
lease = (scratch / 'modules.lock').open('a')
fcntl.flock(lease, fcntl.LOCK_EX)
d = scratch / root.name
d.mkdir(exist_ok=True)
print('Output directory', d, flush=True)
os.environ.update(TMPDIR=str(d), CLANG_MODULE_CACHE_PATH=str(scratch/'clang'),
                  SWIFT_MODULECACHE_PATH=str(scratch/'swift'))
laser = str(Path(shutil.which(os.environ['LASER'])).resolve())
work = scratch / 'reference'
name = 'exact-' + root.name
crate = work / 'modules' / root.name
oracle = root / 'oracle'
report = dict(host=platform.platform())
commands = report['setup'] = []
evidence = d/'evidence.json'


def run(*args,cwd=d,mutant=False):
    cmd = shlex.join([str(a) for a in args])
    for path, var in [(str(scratch), '$CARGO_TARGET_DIR/module-audit'), (str(root), '$CRATE'),
                      (str(target), '$CARGO_TARGET_DIR'),
                      (laser, '$LASER'), (str(Path(laser).parent), '$LASER_DIR')]:
        cmd = cmd.replace(path, var)
    if cwd != d:
        where = '$RUST_TREE' if cwd == rust else '$WORK'
        cmd = f'(cd {where} && {cmd})'
    commands.append(cmd)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if args[:2] == (laser, 'test'):
        # Each invocation names one joined file. An invalidated entry or a
        # compiler error must never count as a mutant caught by a test.
        if p.returncode == int(mutant) and p.stdout.lstrip().startswith('{'):
            result = json.loads(p.stdout)
            entry, = result['entries']
            assert result['test_report_version'] == 2 and result['entry_errors'] == 0
            assert entry['path'] == str(args[2]) and entry['status'] == 'complete'
            states = [case['status'] for case in entry['tests']]
            assert states and set(states) <= {'passed', 'failed'}
            assert states.count('passed') == result['passed']
            assert states.count('failed') == result['failed']
            if result['ok'] == (not mutant) and (result['failed'] > 0) == mutant:
                return p.stdout
    elif p.returncode == 0:
        return p.stdout
    raise RuntimeError(commands[-1]+'\n'+p.stderr[-3500:]+p.stdout[-2000:])


def sha(s):
    return hashlib.sha256(s.encode()).hexdigest()


def proof(target):
    raw = json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert raw['ok'] and raw['lean_certify_ok']
    a=raw['lean_approved_sites']
    return dict(approved=a,residual=raw['lean_total_sites']-a)


def cargo(*args,tree=work):
    return run('cargo',args[0],'--offline','--locked',*args[1:],cwd=tree)


def build():
    run(laser,'build',src,'--target=native64','--lean','--release','--emit-abi',d,'--static-lib',d/'libport.a')


if not __debug__:
    sys.exit("Checks require Python assertions")
snapshots = sorted(p for p in (root.parents[1]/'base/snapshot').iterdir() if p.name.isdigit())
report['base'] = {}
for vend in sorted((root/'vendor/base').rglob('*.lsrk')):
    matches = [p.name for p in snapshots if (p/vend.name).is_file()
               and (p/vend.name).read_bytes()==vend.read_bytes()]
    print(vend.name, 'matches base snapshots', matches, flush=True)
    assert snapshots[-1].name in matches, vend.name
    report['base'][vend.name] = matches
assert report['base']

# Retain older per-file results as history. The post-retest input
# manifest binds this round's three source files to the final replay.
record = json.loads((oracle/'sweep-inputs.json').read_text())
matches = all(hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest
              for path,digest in record['inputs'].items())
pin = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
report['sweep'] = dict(record_sha256=sha((oracle/'sweep-inputs.json').read_text()),
                       inputs_match=matches,compiler_match=record['compiler_pin']==pin)
print('Recorded sweep inputs',report['sweep'],flush=True)
if mode==['full'] and record['compiler_pin']==pin:
    assert matches, 'mutation record has stale inputs'

src = d/'port.lsrk'
body = join()
src.write_text(body)
examples = crate/'examples'
if mode != ['k']:
    if not os.environ.get('RUST_TREE'):
        sys.exit('Set RUST_TREE for Rust comparisons, or use check.sh k to run only K.')
    rust = Path(os.environ['RUST_TREE']).resolve()
    report['rustc'] = run('rustc', '--version').strip()
    report['compiler_pin'] = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    report['compiler_sha256'] = hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    report['rust_pin'] = (run('git', 'rev-parse', 'HEAD', cwd=rust).strip()
                          if (rust/'.git').exists() else os.environ.get('EXACT3_PIN'))
    report['rust_lines'] = {f: (rust/'modules'/root.name/'src'/f).read_bytes().count(b'\n')
                            for f in ('lib.rs', 'tests.rs')}
    if work.exists():
        shutil.rmtree(work)
    prepare(rust,work,run)
    examples.mkdir(exist_ok=True)
if mode in (['full'], ['vectors']):
    shutil.copyfile(oracle/'vectors.rs',examples/'vectors.rs')
    vectors = canonical(cargo('run','--quiet','-p',name,'--example','vectors'))
    (d/'vectors.txt').write_text(vectors)
    shutil.copyfile(oracle/'store.rs',examples/'store.rs')
    probe_args = ('run','--quiet','-p',name,'--example','store')
    reference = cargo(*probe_args)
    (d/'store.txt').write_text(reference)
    if mode == ['vectors']:
        sys.exit(0)
    assert reference == (oracle/'store.txt').read_text(), 'reference probe changed'
    assert vectors == (oracle/'vectors.txt').read_text(), 'Rust vectors differ, see scratch vectors.txt'
if not bench:
    vectors = tests()
    count = vectors.count('pub fn test_')
    assert count>0
    report['source_sha256'] = sha(body)
    two = report['rung2'] = dict(vectors=(oracle/'vectors.txt').read_text().count('pub fn test_'),sha256=sha(vectors),commands=[],refused=[],refused_sha256=[],failed_tests=[])
    two['supplemental'] = count - two['vectors']
    commands = two['commands']
    test = d/'replay.lsrk'
    test.write_text(body+'\n'+vectors)
    verdict=json.loads(run(laser,'test',test,'--json'))
    assert verdict['ok'] and verdict['passed']==count
    assert set(verdict['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    two.update(arms=verdict['arms'],passed=count)
    print(name,'three arms',count,flush=True)
    if mode == ['full']:
        for line in (oracle/'mutations').read_text().splitlines():
            old,new = line.split('|')
            assert old in body,old
            m=d/'mutant.lsrk'
            m.write_text(body.replace(old,new,1)+'\n'+vectors)
            result=json.loads(run(laser,'test',m,'--json',mutant=True))
            two['refused'].append(line)
            two['refused_sha256'].append(hashlib.sha256(m.read_bytes()).hexdigest())
            two['failed_tests'].append([t['name'] for t in result['entries'][0]['tests']
                                        if t['status']=='failed'])
        assert two['refused']
    one = report['rung1'] = dict(commands=[])
    commands = one['commands']
    one['native64']=proof('native64')
    build()
    one['wasm32']=proof('wasm32')
    run(laser,'build',test,'--target=wasm32','--lean','--release','-o','replay.wasm')
    wasm=run('node',oracle/'wasm.js','replay.wasm')
    assert int(wasm.split()[-1])==count
    one['wasm_tests']=count
    print('Lean',one['native64'],'Wasm',count,'mutations',len(two['refused']),flush=True)
    if mode == ['k']:
        sys.exit(0)


def differential():
    pkg, dest = name, examples
    stem = 'compare_' + root.name.replace('-', '_')
    mod = dest/'audit_port'
    mod.mkdir()
    adapter = (oracle/'adapter/lib.rs').read_text().replace('mod k;', 'pub(super) mod k;')
    for method in ['from_bytes','from_parts','from_pages']:
        adapter = adapter.replace('fn '+method+'(', 'pub(super) fn '+method+'(')
    (mod/'mod.rs').write_text(adapter)
    instrumented = watch((d/'port.rs').read_text(), sampled=True)
    (mod/'k.rs').write_text(instrumented)
    shutil.copyfile(oracle/'sample.rs',dest/'sample.rs')
    src = oracle/'differential.rs'
    shutil.copyfile(src,dest/(stem+'.rs'))
    compile_args = ('rustc','--release','-p',pkg,'--example',stem,'--','-Lnative='+str(d),'-lstatic=port')
    exe = target/'release/examples'/stem
    # Negative control in a temporary adapter. Require the named missed
    # call, never a build failure, wrong ordinary answer or unrelated panic.
    path = mod/'mod.rs'
    clean = path.read_text()
    start = clean.index('{', clean.index('pub fn validate_android_saf_uri')) + 1
    fault = clean[:start] + """
    if uri.len() > 8 {
        return exact_documents_parity::validate_android_saf_uri(uri)
            .map_err(|_| DocumentsError::InvalidSafUri(uri.into()));
    }""" + clean[start:]
    try:
        path.write_text(fault)
        cargo(*compile_args)
        commands.append('$CARGO_TARGET_DIR/release/examples/'+stem+' 7315309 (partial Rust fallback)')
        result = subprocess.run([exe,'7315309'],cwd=d,capture_output=True,text=True)
        reason = 'missing K call doc_saf in saf'
        assert result.returncode != 0 and reason in result.stderr, result.stderr[-2000:]
        print('Refused generated fallback:',reason,flush=True)
    finally:
        path.write_text(clean)
    rollover = []
    for checked, debug in [('true','false'), ('false','true')]:
        profile = 'profile.dev.package.'+pkg+'.'
        cargo('rustc', '--config',profile+'overflow-checks='+checked,
              '--config',profile+'debug-assertions='+debug,*compile_args[2:])
        observed = run(target/'debug/examples'/stem,'rollover='+checked).strip()
        assert observed == f'overflow_checks={checked} debug_assertions={debug}', observed
        rollover.append(observed)
    cargo(*compile_args)
    out = run(exe,'7315309')
    print(out,flush=True)
    counts, sampled = {}, {}
    for line in out.splitlines():
        label, n = line.removeprefix('watch ').split()
        table = sampled if line.startswith('watch ') else counts
        assert label not in table
        table[label] = int(n)
    assert 'manifest_pages' in sampled and sampled['manifest_pages']==sampled['manifest']
    assert set(sampled)==set(counts)|{'manifest_pages'} and min(sampled.values())>0
    assert set(counts)==set('saf multipart manifest policy protection identity entry'.split()) and min(counts.values())>=1_000_000
    return dict(seed=7315309,counts=counts,sha256=sha(src.read_text()),
                rollover=rollover,generated_dependencies=sampled, sample_sha256=sha((oracle/'sample.rs').read_text()),
                fallback_refused=dict(reason=reason,sha256=sha(fault)),
                bindings_sha256=binding_digest(instrumented))


# Only the test build changes a successful ABI return. The public
# operation must observe the altered status, output bytes or state.
changes = {
    'doc_key': 'out_ret = u32::MAX;',
    'doc_variant': 'out_ret = 1;',
    'doc_fields': 'out_ret = 5;',
    'doc_serde_expect': 'out_ret = 0;',
    'doc_view_change': 'out_ret = 1 << 32;',
    'doc_frame': 'out_ret = 2;',
    'doc_protection_tag': 'out_ret = 3;',
    'doc_saf': 'out_ret = 2;',
    'doc_write': 'out_ret = 9;',
    'doc_open': 'out_ret = 2;',
    'doc_count': 'out_ret += 1;',
    'doc_get': 'out_ret = 0;',
    'doc_keep_mode': 'out_ret = 3 << 32;',
    'doc_boundary': 'out_ret = false;',
    'doc_header': 'out_ret = 0;',
    'doc_read': 'out_ret = 0;',
}


sample_changes = {
    'doc_hash_end': 'out_ret = false;',
    # A generated map can begin with an ignored extension. Force a
    # different request for that key too (the first field expects u64).
    'doc_key': 'out_ret = if out_ret == u32::MAX { 0 } else { u32::MAX };',
    'doc_protection_tag': 'out_ret = (out_ret + 1) % 4;',
    'doc_saf': 'out_ret = if out_ret == 2 { 1 } else { 2 };',
    'doc_open': 'out_ret = 2;',
    'doc_boundary': 'out_ret = !out_ret;',
}


def binding_digest(text):
    # The generator records the absolute path in its command comment.
    return sha(text.replace(str(src), '$SOURCE'))


def watch(bindings, sampled=False):
    edits = sample_changes if sampled else changes
    result=[]
    patched=set()
    for line in bindings.splitlines(True):
        if line.startswith('pub fn '):
            entry=line.split('(')[0].split()[-1]
        result.append(line)
        if line.strip()=='LaserError::from_status(st)?;' and entry in edits:
            patched.add(entry)
            if sampled:
                result.append(f'    if crate::sample::hit("{entry}") {{ {edits[entry]} }}\n')
                continue
            result.append(f'    #[cfg(test)] if crate::calls::hit("{entry}") '
                          f'{{ {changes[entry]} }}\n')
    assert patched==set(edits)
    return ''.join(result)


def discarded_answer(original, bindings, info):
    # In a separate scratch build, leave the reference answer intact
    # after calling the binding with the probe's arguments. A missing
    # call, compile error or unrelated panic cannot satisfy this control.
    case='calls::saf'
    text=original.read_text().replace('#![forbid(unsafe_code)]', '')
    start=text.index('{',text.index('pub fn validate_android_saf_uri('))+1
    ignored='let _ = k::doc_saf(uri.as_bytes()).unwrap();'
    seeded=text[:start]+'\n    '+ignored+text[start:]+'\n#[cfg(test)] mod k;\n'
    original.write_text(seeded)
    bindings.write_text(watch((d/'port.rs').read_text()))
    cmd=['cargo','test','--offline','--locked','--lib','-p',name,'--','--exact',case]
    commands.append('(cd $WORK && '+shlex.join(cmd)+')')
    p=subprocess.run(cmd,cwd=work,capture_output=True,text=True)
    assert (p.returncode==101 and f'test {case} ... FAILED' in p.stdout
            and 'ignored K result doc_saf' in p.stdout), p.stderr[-2000:]+p.stdout
    info['discard_refused']=dict(test=case,sha256=sha(seeded))


def integrate():
    global commands
    info=report['rung3']=dict(commands=[])
    commands=info['commands']
    # No reference implementation or enabled fallback in the overlaid crate.
    source=crate/'src'
    original=source/'lib.rs'
    k=source/'k.rs'
    link=crate/'build.rs'
    tests=(rust/'modules'/root.name/'src/tests.rs').read_bytes()
    assert tests==(source/'tests.rs').read_bytes()
    info['runtime_sha256'] = sha((oracle/'adapter/runtime.rs').read_text())
    info['adapter_sha256']=sha((oracle/'adapter/lib.rs').read_text())
    info['dependent_tests_sha256']=hashlib.sha256((work/'modules/registry/src/tests.rs').read_bytes()).hexdigest()
    info['tests_sha256']=hashlib.sha256(tests).hexdigest()
    info['differential']=differential()
    module='\n#[cfg(test)] mod calls;\n'
    args=('test','--lib','-p',name,'--','calls::')
    try:
        # Substitute all original answers. Demand a specific failure for each operation.
        shutil.copyfile(oracle/'adapter/calls.rs',source/'calls.rs')
        info['calls_sha256']=sha((source/'calls.rs').read_text())
        with original.open('a') as f:
            f.write(module)
        neg=['cargo','test','--offline','--locked',*args[1:]]
        commands.append('(cd $WORK && '+shlex.join(neg)+')')
        p=subprocess.run(neg,cwd=work,capture_output=True,text=True)
        failed=sorted(re.findall(r'test (calls::\S+) \.\.\. FAILED',p.stdout))
        assert p.returncode==101 and len(failed)==p.stdout.count('missing K call')>0, p.stderr[-2000:]+p.stdout
        info['rust_bypass_refused']=failed
        link.write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("PORT_DIR"));println!("cargo:rustc-link-lib=static=port");}\n')
        os.environ['PORT_DIR'] = str(d)
        discarded_answer(original,k,info)
        shutil.copyfile(oracle/'adapter/lib.rs',original)
        shutil.copyfile(d/'port.rs',k)
        assert (source/'tests.rs').read_bytes()==tests
        for key,pkg in [('crate',name),('dependent','exact-module-registry')]:
            result=cargo('test','--lib','-p',pkg)
            print(result,flush=True)
            info[key]=re.findall(r'test (\S+) \.\.\. ok',result)
            info[key+'_passed']=len(info[key])
            assert len(info[key])==int(re.search(r'test result: ok. (\d+) passed',result)[1])>0
        actual = cargo(*probe_args)
        (d/'store-adapter.txt').write_text(actual)
        assert actual == reference, 'native store comparison failed, see scratch output'
        info['store'] = dict(sha256=sha(actual), comparisons=len(actual.splitlines()))
        # Supplemental exercises run separately from the untouched suites.
        shutil.copyfile(oracle/'adapter/runtime.rs',source/'runtime.rs')
        with original.open('a') as f:
            f.write('\n#[cfg(test)] mod runtime;\n')
        result = cargo('test','--lib','-p',name,'--','runtime::')
        print(result,flush=True)
        info['runtime'] = re.findall(r'test (runtime::\S+)(?: - should panic)? \.\.\. ok',result)
        assert len(info['runtime']) == int(re.search(r'test result: ok. (\d+) passed',result)[1]) > 0
        k.write_text(watch((d/'port.rs').read_text()))
        with original.open('a') as f:
            f.write(module)
        result=cargo(*args)
        passed=sorted(re.findall(r'test (calls::\S+) \.\.\. ok',result))
        assert failed==passed, result
        print('Rust bypasses refused and changed K answers observed',len(passed),flush=True)
        info['result_dependencies']=passed
        info['instrumented_raw_sha256']=sha(k.read_text())
        info['instrumented_sha256']=binding_digest(k.read_text())
        info['k_calls']=passed
    finally:
        (source/'calls.rs').unlink(missing_ok=True)
        (source/'runtime.rs').unlink(missing_ok=True)
        shutil.copyfile(rust/'modules'/root.name/'src/lib.rs',original)
        k.unlink(missing_ok=True)
        link.unlink(missing_ok=True)
    evidence.write_text(json.dumps(report,indent=2)+'\n')


if not bench:
    integrate()


def measure():
    import statistics
    build()
    example=examples/'baseline.rs'
    shutil.copyfile(d/'port.rs', examples/'bindings.rs')
    example.write_text('#[path="bindings.rs"] mod k;\n' +(oracle/'bench.rs').read_text()+'''
fn main(){
    use std::{hint::black_box,time::Instant};
    assert_eq!(once(true),once(false));
    let k=std::env::args().nth(1).unwrap()=="k";
    let t=Instant::now();
    for _ in 0..ROUNDS { black_box(once(black_box(k))); }
    println!("{}",t.elapsed().as_nanos());
}''')
    cargo('rustc','--release','-p',name,'--example','baseline','--','-Lnative='+str(d),'-lstatic=port')
    exe=Path(os.environ['CARGO_TARGET_DIR'])/'release/examples/baseline'
    def sample(arm):
        # The executable prints one integer. wait4 returns this child's high water mark.
        with subprocess.Popen([exe,arm], stdout=subprocess.PIPE, text=True) as proc:
            _, status, usage = os.wait4(proc.pid, 0)
            proc.returncode = os.waitstatus_to_exitcode(status)
            assert not proc.returncode, proc.returncode
            return [int(proc.stdout.read()), usage.ru_maxrss * (1 if sys.platform == 'darwin' else 1024)]
    sample('k')
    sample('rust')
    pairs=[{arm:sample(arm) for arm in (['k','rust'] if i%2 else ['rust','k'])} for i in range(7)]
    result=dict(workload=root.name,units=['elapsed_ns','peak_process_rss_bytes'],pairs=pairs,
                medians={a:[statistics.median(p[a][i] for p in pairs) for i in range(2)] for a in ('rust','k')})
    print(json.dumps(result,indent=2))
    (d/'baseline.json').write_text(json.dumps(result,indent=2)+'\n')
if bench: measure()
