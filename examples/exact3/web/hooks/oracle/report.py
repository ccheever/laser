from pathlib import Path
from hashlib import sha256
import json, os, subprocess
from adapter.install import instrument
import integration
work=Path(os.environ['TMPDIR'])

def read(name):
    return json.loads((work/(name+'.json')).read_text())

def linkage():
    # Compare the objects actually bundled with the Rust crate. Compiler
    # revisions can change the generated source comment without changing code.
    library=work/'libhooks.a'
    linked=work/'libhook_ffi.rlib'
    names=subprocess.check_output(['ar','-t',library],text=True).splitlines()
    digests=[]
    for name in names:
        if name.startswith('__.SYMDEF'):continue
        raw=subprocess.check_output(['ar','-p',library,name])
        assert raw and raw==subprocess.check_output(['ar','-p',linked,name])
        digests.append(sha256(raw).hexdigest())
    assert digests
    def code(s):
        return [line for line in s.splitlines() if not line.lstrip().startswith('//')]
    assert code(instrument((work/'abi/hooks.rs').read_text()))==code((work/'observed.rs').read_text())
    return dict(compiler_pin=(work/'adapter-pin').read_text().strip(),
                object_sha256=digests,bindings_match_excluding_comments=True,
                checked_against=sha256(library.read_bytes()).hexdigest())

def summarize(e):
    faults=read('faults')
    survived=[row for data in faults.values() for row in data['survived']]
    assert len(faults)==len(list(Path('.').glob('*.lsrk')))
    for row in survived:
        assert row['file']=='emission.lsrk' and row['line']=='165' and row['became']=='true' and row['was']=='false',row
    assert all(f['tried']==6 for f in faults.values())
    r=e['rung2']
    r['vectors_sha256']=sha256(Path('oracle/vectors.tsv').read_bytes()).hexdigest()
    r['wasm']['inputs']=['oracle/vectors.tsv','oracle/observed.tsv']
    r['generated_checks']=sum(int(s.split('=')[-1]) for s in r['generated'])
    assert r['generated_checks']==10106496+4000000+16384
    r['cases_per_arm']=r['tests']['passed']+r['captured_tests']['passed']
    r['kmutate']=dict(command='python3 -B oracle/mutate.py 6',seed=1172,
                      tried=sum(f['tried'] for f in faults.values()),survivors=survived,files=sorted(faults),per_file=faults)
    r['combined']=read('combined')
    recorded=Path('oracle/observed.tsv').read_bytes()
    assert (work/'observed.tsv').read_bytes()==recorded, 'captured Rust outputs changed'
    r['harvest']=dict(command='python3 -B oracle/capture.py',calls=len((work/'observations.jsonl').read_text().splitlines()),
                      distinct=len(recorded.splitlines()),sha256=sha256(recorded).hexdigest(),
                      runs={name:read('capture-'+name) for name in ['hooks','submit','form','exchange']})
    r['captured_tests']=read('observed')
    assert r['captured_tests']['ok'] and r['captured_tests']['passed']==r['harvest']['distinct']
    e['rung3']=integration.results()
    e['rung3']['linkage']=linkage()
    # The separate stored stock retry covers the earlier failure set. It
    # is a comparison, never a waiver of a failure on the current run.
    stock_path=Path('oracle/stock-results.json')
    stock=json.loads(stock_path.read_text())
    integrated=e['rung3']
    diagnostics=integrated['diagnostics']['adapter-full-web']
    integrated['stock_retry_comparison']=dict(
        reference=str(stock_path),sha256=sha256(stock_path.read_bytes()).hexdigest(),
        same_failed_tests=stock['failed_by_target']==integrated['web']['failed_by_target'],
        same_diagnostics=sorted(stock['assertions'])==sorted(diagnostics),
        diagnostics=len(diagnostics),stock_passed=stock['passed_tests'])
    assert all(n in e['rung3']['adapter'] for n in ['hooks','submit','form','exchange'])
    e['rung3']['commands']=['python3 -B oracle/suites.py stock','python3 -B oracle/integration.py']
    e['rung3']['adapter_command']='rustc --edition=2021 -O --crate-type=rlib --crate-name hook_ffi -L native=$TMPDIR -l static=hooks $TMPDIR/observed.rs -o $TMPDIR/libhook_ffi.rlib'
    e['rung3']['fixture_command']='node oracle/fixtures.mjs <scratch>/fixtures.json'
    e['rung3']['history']=['First adapter build of web/tests/events.rs failed with E0432 unresolved import crate::hook_ffi. Retried with module-local extern crate.',
        'The first owner adapter build missed facts::retires used by drops_controls (E0599). Restored that sibling provider and stopped probes after incomplete builds.',
        'Range probe setup failed without app.json, then with manifest-required /app. Retried with the upstream fixture manifest.']
    encoded=json.dumps(e,indent=2)
    for k in ('TMPDIR','CARGO_TARGET_DIR','HOME'):
        if os.environ.get(k):
            encoded=encoded.replace(os.environ[k],'$'+k)
    Path('evidence.json').write_text(encoded+'\n')
    print('Compared files',e['rung3']['outputs'],flush=True)
    print('Whole web', {k:v for k,v in e['rung3']['web'].items() if k!='failures'})
    if not e['rung3']['ok']:
        raise SystemExit('Rung 3 refused. See evidence.json for stock and adapter failures.')

if __name__=='__main__':summarize(read('differential'))
