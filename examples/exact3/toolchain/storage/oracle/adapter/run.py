"""Exercise just the storage replacements in a disposable Unix workspace."""
import fcntl
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parents[1] / 'oracle/adapter'))
from overlay import install
from audit import audit
from skip import probe

# Fixed contract for the storage group. Missing calls are reported even
# when stock and overlay return exactly the same answers.
ENTRIES = {'xtc_'+name for name in """
cache_pack cache_payload cache_tree cache_install cache_names cache_stage_name cache_walk marker_read
cache_fast cache_listed cache_difference admit_step keep_name keep_step
local_checked recheck_step local_located local_overlap local_reason local_record
local_record_bound local_require_origin storage_step apart_step place_step
place_add place_chain place_get resolve_step entered_step resolve_reason marker_slots
marker_bound marker_encode marker_decode cache_digest
""".split()}


def check_overlay(path=None):
    reviewed = json.loads((HERE/'adapter/reviewed.json').read_text())
    overlay = path or HERE/'overlay.py'
    if hashlib.sha256(overlay.read_bytes()).hexdigest()!=reviewed.pop('overlay.py'):
        raise ValueError('changed storage overlay.py')
    return reviewed


def overlay_control(work,base):
    # Keep the K call but return the original located body. Confirm
    # this concrete generator edit fails the same pre-install gate.
    stock = (base/'src/local.rs').read_text()
    begin = stock.index('{',stock.index('pub fn located('))
    body = stock[begin+1:stock.index('\n}',begin)]
    source = (HERE/'overlay.py').read_text()
    call = 'crate::xtc::xtc_local_located(origin.as_bytes()).unwrap()'
    assert source.count(call)==1
    altered = source.replace(call,'let _ = '+call+';'+json.dumps(body)[1:-1].replace(chr(39),chr(92)+chr(39)))
    compile(altered,'overlay.py','exec')
    test = work/'fallback-overlay.py'
    test.write_text(altered)
    try:
        check_overlay(test)
    except ValueError as error:
        assert str(error)=='changed storage overlay.py'
        return True
    raise AssertionError('overlay fallback accepted')


def bind(work, base):
    reviewed = check_overlay()
    src = base/'src'
    install(base)
    # A Rust fallback in a caller can preserve both the result and call
    # log. Check the actual emitted callers, including unexercised paths.
    assert set(reviewed)=={'local.rs','cache.rs','installer.rs','xtc_storage.rs','xtc_resolver.rs'}
    for file,digest in reviewed.items():
        assert hashlib.sha256((src/file).read_bytes()).hexdigest()==digest, 'changed storage caller '+file
    with (src/'lib.rs').open('a') as out:
        out.write('\n#[allow(dead_code,unused_imports)]\nmod xtc;\n')
    (base/'build.rs').write_text('''fn main() {
    let dir = std::env::var("XTC_LIB").unwrap();
    println!("cargo:rerun-if-env-changed=XTC_LIB");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=storage");
    println!("cargo:rerun-if-changed={dir}/libstorage.a");
}
''')
    h = hashlib.sha256((work/'libstorage.a').read_bytes())
    used = set()
    for file in sorted(src.glob('*.rs')):
        h.update(file.read_bytes())
        used.update(re.findall(r'\bxtc::(xtc_\w+)\(', file.read_text()))
    assert used == ENTRIES, (used-ENTRIES, ENTRIES-used)
    fingerprint = h.hexdigest()
    bindings = (work/'xtc.rs').read_text()
    pattern = r'(let st = unsafe \{ laser_(xtc_\w+)\(.*?\n    LaserError::from_status\(st\)\?;)'
    def observe(m):
        return m[1] + f'\n    crate::xtc::xtc_call_log("{m[2]}");'
    bindings = re.sub(pattern, observe, bindings) + '''
fn xtc_call_log(name:&str) {
    use std::io::Write;
    if let Some(path)=std::env::var_os("XTC_SYMBOLS") {
        let mut file=std::fs::OpenOptions::new().append(true).open(path).unwrap();
        file.write_all(format!("FINGERPRINT {name}\\n").as_bytes()).unwrap();
    }
}
'''.replace('FINGERPRINT', fingerprint)
    (src/'xtc.rs').write_text(bindings)
    # The lead's per-entry early-return control links a library named xtc.
    shutil.copyfile(work/'libstorage.a', work/'libxtc.a')
    controls = probe(work, src/'xtc.rs', ENTRIES, fingerprint)
    controls['overlay_sha256']=hashlib.sha256((HERE/'overlay.py').read_bytes()).hexdigest()
    return fingerprint, controls


def suite(work, tree, package, leg, env, fingerprint):
    log = work/(leg+'-'+package+'.log')
    symbols = log.with_suffix('.calls')
    symbols.write_text('')
    cmd = ['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
    with log.open('w') as output:
        result = subprocess.run(cmd, cwd=tree, env=dict(env,XTC_SYMBOLS=str(symbols)),
                                stdout=output, stderr=subprocess.STDOUT)
    text = log.read_text(errors='replace')
    assert 'test storage_audit_settle_without_archive ...' not in text, 'supplemental test in stock inventory'
    tests = re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    cases = sorted(re.findall(r'^test (\S+) \.\.\. ok$',text,re.M))
    failures = sorted(re.findall(r'^---- (.+) stdout ----$',text,re.M))
    item = dict(leg=leg, package=package, command=' '.join(cmd), exit=result.returncode,
                passed=sum(int(t[0]) for t in tests), failed=sum(int(t[1]) for t in tests),
                ignored=sum(int(t[2]) for t in tests), failures=failures,
                cases_sha256=hashlib.sha256('\n'.join(cases).encode()).hexdigest())
    item['build_errors'] = [line[:300] for line in text.splitlines()
                            if line.startswith(('error[E','error: doctest failed','error: could not compile'))]
    if result.returncode:
        lines = text.splitlines()
        item['output'] = [line[:500] for line in lines if any(s in line for s in
                       ['panicked at','compatibility check','error:', 'SUN_LEN',' ... FAILED'])][:20]
        if not item['output']: item['output'] = [text[-1400:]]
    if leg=='overlay':
        item.update(audit(symbols,ENTRIES,fingerprint))
    else:
        assert not symbols.read_bytes()
    print(leg,package,item['passed'],'passed',item['failed'],'failed',
          sum(item.get('symbols',{}).values()),'K calls',flush=True)
    return item


def integrated(work, report):
    # Both standalone and full checks use a fixed workspace for Cargo
    # path identity. Never replace a tree while its tests are running.
    with (work/'workspace.lock').open('a') as guard:
        fcntl.flock(guard,fcntl.LOCK_EX)
        run_suites(work,report)


def settle(work,tree,leg,env,fingerprint):
    # Keep the supplemental call counts separate from the unmodified
    # test inventory. Both builds exercise the original lib.rs::settle.
    lib = tree/'toolchain/src/lib.rs'
    original = lib.read_bytes()
    fixture = (HERE/'settle.rs').read_bytes()
    data = work/(leg+'-settle.json')
    data.unlink(missing_ok=True)
    log = work/(leg+'-settle.log')
    symbols = log.with_suffix('.calls')
    symbols.write_text('')
    cmd = ['cargo','test','--offline','--locked','-p','exact-toolchain','--lib',
           'storage_audit_settle_without_archive','--','--exact']
    try:
        lib.write_bytes(original+b'\n'+fixture)
        with log.open('w') as output:
            r = subprocess.run(cmd,cwd=tree,env=dict(env,XTC_SYMBOLS=str(symbols),XTC_SETTLE=str(data)),
                               stdout=output,stderr=subprocess.STDOUT)
        assert r.returncode==0 and data.exists(),log.read_text()[-1800:]
    finally:
        lib.write_bytes(original)
    answers = json.loads(data.read_text())
    assert len(answers)==8 and answers[0] is None and all(answers[1:])
    item = dict(leg=leg,command=' '.join(cmd),cases=len(answers),
                answers_sha256=hashlib.sha256(data.read_bytes()).hexdigest(),
                fixture_sha256=hashlib.sha256(fixture).hexdigest())
    if leg=='overlay':
        assert data.read_bytes()==(work/'stock-settle.json').read_bytes(),answers
        hits = audit(symbols,ENTRIES,fingerprint)['symbols']
        assert hits.get('xtc_admit_step',0)>0,hits
        item['symbols']=hits
    else:
        assert not symbols.read_bytes()
    print(leg,'supplementary settle cases',len(answers),flush=True)
    return item


def run_suites(work, report):
    tree = work/'workspace'
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(Path(os.environ['RUST_TREE']).resolve(),tree,symlinks=True,
                    ignore=shutil.ignore_patterns('.git','target','__pycache__'))
    # copytree preserves the pin's old mtimes. Cargo can otherwise
    # reuse the last supplemental lib test at this same workspace path.
    # Invalidate it before testing either unmodified package.
    (tree/'toolchain/src/lib.rs').touch(exist_ok=True)
    # pack_test.py asks Git for the source inventory.
    for cmd in [['git','init','-q'],['git','add','-f','.']]:
        subprocess.run(cmd,cwd=tree,check=True)
    env = dict(os.environ,XTC_LIB=str(work),RUST_TEST_THREADS='1',
               CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_TEST_DEBUG='0')
    env.setdefault('CARGO_HOME',str(Path.home()/'.cargo'))
    env.setdefault('RUSTUP_HOME',str(Path.home()/'.rustup'))
    env['HOME'] = str(work/'tmp')
    env['TMPDIR'] = env.get('XTC_SESSION_TMP',env['TMPDIR'])
    original = {}
    fingerprint = None
    report['status'] = 'incomplete'
    for leg in ['stock','overlay']:
        if leg=='overlay':
            report['overlay_fallback_rejected']=overlay_control(work,tree/'toolchain')
            fingerprint, report['binding_controls'] = bind(work,tree/'toolchain')
        for package in ['exact-toolchain','exact-cli']:
            row = suite(work,tree,package,leg,env,fingerprint)
            report['commands'].append(row)
            if row['build_errors'] or not row['passed'] or len(row['failures'])!=row['failed'] or bool(row['exit'])!=bool(row['failed']):
                raise RuntimeError(str(row.get('output','test accounting failure')))
            if leg=='stock':
                original[package]=row
            else:
                assert row['symbols'], 'overlay ran without K'
                for key in ('exit','passed','failed','ignored','failures','cases_sha256'):
                    assert original[package][key]==row[key], (package,key,original[package][key],row[key])
        report.setdefault('supplementary_settle',[]).append(settle(work,tree,leg,env,fingerprint))
    reached = {name for row in report['commands'] for name in row.get('symbols',{})}
    report['unreached'] = sorted(ENTRIES-reached)
    # The stock crate has no call to archive-free admission. All other
    # entries ran on this corpus. A new missing call must fail the check.
    assert ENTRIES-reached <= {'xtc_admit_step'}, report['unreached']
    if any(r['exit'] for r in original.values()):
        report['status'] = 'blocked by stock test failures'
    elif report['unreached']:
        report['status'] = 'unreached storage entries'
    else:
        report['status'] = 'Unix suites passed'
