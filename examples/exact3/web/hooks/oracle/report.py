from pathlib import Path
from hashlib import sha256
import json, os, subprocess, re, csv, mutate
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
    current={k:v for k,v in faults.items() if not v['historical']}
    history={k:v for k,v in faults.items() if v['historical']}
    assert set(faults)=={p.name for p in Path('.').glob('*.lsrk')}
    vendor=mutate.vendor_hash()
    for path,f in faults.items():
        assert f['sha256']==sha256(Path(path).read_bytes()).hexdigest()
        assert f['vendor_sha256']==vendor and f['inputs']==mutate.inputs(path)
        assert f['suite_sha256']==mutate.key(f) and f['tried']>0
        assert f['historical']==(f['compiler_pin']!=e['compiler_pin'])
    assert 'hooks.lsrk' in current
    reasons=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    for data in faults.values():
        for row in data['survived']:
            change=(row['file'],row['line'],row['was'],row['became'])
            assert change in [('emission.lsrk','165','false','true'),('hooks.lsrk','163','>','>=')],row
            assert any(r['file']==row['file'] and r['line']==row['line'] and r['reason'] for r in reasons)
    r=e['rung2']
    corpora=['oracle/vectors.tsv','oracle/adoption.tsv','oracle/observed.tsv']
    r['inputs']={name:dict(sha256=sha256(Path(name).read_bytes()).hexdigest(),
                           rows=len(Path(name).read_bytes().splitlines())) for name in corpora}
    r['wasm']['inputs']=corpora
    r['generated_checks']=sum(int(s.split('=')[-1]) for s in r['generated'])
    for mode in ('true','false'):
        line,=[s for s in r['generated'] if 'audit='+mode in s]
        samples,presses,errors,checks=map(int,re.findall(r'=(\d+)',line))
        assert samples>=1_000_000 and 0<errors<samples and 0<presses<samples and checks==samples*10,line
    assert len(r['generated'])==6 and any('plan+action' in s and int(s.split('=')[-1])>=4_000_000 for s in r['generated'])
    r['cases_per_arm']=r['tests']['passed']+r['captured_tests']['passed']
    r['kmutate']=dict(command='python3 -B oracle/mutate.py 40',seed=1172,
                      tried=sum(f['tried'] for f in current.values()),
                      survivors=[row for data in current.values() for row in data['survived']],
                      per_file=current,historical_only=history)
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
    e['rung3']['commands']=["python3 -B -c 'import integration; integration.before()'",
                            "python3 -B -c 'import integration; integration.adapter()'"]
    assert e['rung3']['linkage']['compiler_pin']==e['compiler_pin']
    assert r['adapter_controls']['refused']==r['adapter_controls']['checked']>0
    e['rung3']['adapter_command']='rustc --edition=2021 -O --crate-type=rlib --crate-name hook_ffi -L native=$TMPDIR -l static=hooks $TMPDIR/observed.rs -o $TMPDIR/libhook_ffi.rlib'
    e['rung3']['fixture_command']='node oracle/fixtures.mjs <scratch>/fixtures.json'
    e['rung3']['history']=['First adapter build of web/tests/events.rs failed with E0432 unresolved import crate::hook_ffi. Retried with module-local extern crate.',
        'The first owner adapter build missed facts::retires used by drops_controls (E0599). Restored that sibling provider and stopped probes after incomplete builds.',
        'Range probe setup failed without app.json, then with manifest-required /app. Retried with the upstream fixture manifest.']
    encoded=json.dumps(e,indent=2)
    for k in ('TMPDIR','CARGO_TARGET_DIR','RUST_TREE','HOME'):
        if os.environ.get(k):
            encoded=encoded.replace(os.environ[k],'$'+k)
    Path('evidence.json').write_text(encoded+'\n')
    print('Compared files',e['rung3']['outputs'],flush=True)
    print('Whole web', {k:v for k,v in e['rung3']['web'].items() if k!='failures'})
    if not integrated['stock_equivalent']:
        raise SystemExit('Stock comparison failed. See evidence.json for stock and adapter results.')
    print('Stock comparison passed. Rung 3:',integrated['ok'])

if __name__=='__main__':summarize(read('differential'))
