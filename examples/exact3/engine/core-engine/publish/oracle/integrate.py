from pathlib import Path as P
from adapter.install import install, tree_copy, write, package, modules
import os, re, subprocess, json

def suite(tree,work,label,args):
    cmd=['cargo','test','--offline','--locked',*args]
    print(*cmd,flush=True)
    log=work/(label+'.log')
    env=os.environ.copy()
    calls=log.with_suffix('.calls')
    calls.unlink(missing_ok=True)
    bypass=label.startswith("bypass_")
    tracked=bypass or label=="work_native" or label in ('library','row_pairs','ignored_pairs','native_pairs','native_ignored','native_kept')
    if tracked: env['CE_CALLS']=str(calls)
    with log.open('w') as f:
        result=subprocess.run(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    out=log.read_text()
    counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',out)
    info={'command':' '.join(cmd).replace(str(work),'$TMPDIR'),'exit':result.returncode}
    for i,name in enumerate(['passed','failed','ignored']):
        info[name]=sum(int(r[i]) for r in counts)
    if result.returncode or not counts:
        errors=re.findall(r'(?m)^error[^\n]*\n(?:[^\n]+\n){0,4}',out)
        failures=[line for line in out.splitlines() if ' ... FAILED' in line]
        detail='\n'.join(errors+failures) if errors else out[-2600:]
        info['failure']=detail.replace(str(work),'$TMPDIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    if tracked and not result.returncode:
        required=json.loads(P('oracle/required.json').read_text()).get(label,{}).copy()
        if label=='library' and '--' not in args:
            required.update(json.loads(P('oracle/required.json').read_text())['work_default'])
        def selected(case):
            return '--lib' not in args or case in required or case.startswith(('kept_tests::','publisher::'))
        entries={}
        for line in calls.read_text().splitlines() if calls.exists() else []:
            case,op=line.split('\t')
            if selected(case):
                entries.setdefault(case,set()).add(op)
        info['observed']={case:sorted(ops) for case,ops in sorted(entries.items())}
        expected={line[5:].split(' ')[0] for line in out.splitlines()
                  if line.startswith('test ') and line.endswith(' ... ok')
                  and selected(line[5:].split(' ')[0])}
        assert expected
        accepted=expected==set(entries)
        if bypass:
            info['bypass_rejected']=not accepted and not entries
            info['missing_calls']=sorted(expected-set(entries))
        else:
            assert accepted, (expected-set(entries),set(entries)-expected)
            if label.startswith('native_') or label=='ignored_pairs':
                needed={'ce_publish_finish'}
                if label!='native_kept':
                    needed.update(['ce_collect_core_row_pairs','view_register','view_request'])
                required={case:sorted(needed) for case in expected}
            def missing(name,actual):
                return set(required[name])-actual
            for name in required:
                assert not missing(name,entries[name]), (name,missing(name,entries[name]))
            # A passing Rust result with a missing ABI operation is a failure
            # even if other calls from the same test succeeded.
            denied=0
            for name,ops in required.items():
                for omitted in ops:
                    assert omitted in missing(name,entries[name]-{omitted})
                    denied+=1
            info['trace_omissions_rejected']=denied
    if label=='library':
        info['owned_cases']=[line.split(' ...')[0][5:] for line in out.splitlines()
            if line.startswith(('test kept_tests::','test publisher::')) and line.endswith(' ... ok')]
    print({k:v for k,v in info.items() if k not in ('observed','owned_cases')},flush=True)
    return info

def check(rust,work,abi):
    tree=tree_copy(rust,work)
    for path in [P('Cargo.lock'),package/'Cargo.toml',*(package/f'src/{name}.rs' for name in modules)]:
        write(tree/path,(rust/path).read_text())
    tests=tree/package/'tests/ce_publisher_capture.rs'
    source=P('oracle/stock.rs').read_text()
    write(tests,source)
    path=work/'stock.tsv'
    path.unlink(missing_ok=True)
    os.environ['CE_TRACE']=str(path)
    args=['-p','exact-core-engine','--test','ce_publisher_capture']
    info={}
    bits=path.with_suffix('.geometry')
    bits.unlink(missing_ok=True)
    info['stock']=suite(tree,work,'reference',args)
    original=path.read_text() if path.exists() else None
    reference=bits.read_bytes() if bits.exists() else None
    bits.unlink(missing_ok=True)
    info['stock_contract']=suite(tree,work,'stock_contract',['-p','exact-core-engine','--test','contract'])
    install(rust,tree,abi)
    path.unlink(missing_ok=True)
    info['comparison']=suite(tree,work,'comparison',args)
    info['equal']=bool(original and path.exists() and path.read_text()==original==P('oracle/deltas.txt').read_text())
    info['geometry_equal']=bool(reference and bits.exists() and bits.read_bytes()==reference==P('oracle/geometry.txt').read_bytes())
    info['equal'] &= info['geometry_equal']
    if info['equal']:
        info['vectors']=original.splitlines()
    tests.unlink()
    info['engine']=suite(tree,work,'engine',['-p','exact-core-engine','--no-fail-fast'])
    if info['engine']['exit']!=0:
        # Cargo may stop at one build failure before it executes any binary.
        # Keep the full failure above, then run all remaining test targets.
        info['library']=suite(tree,work,'library',['-p','exact-core-engine','--lib'])
        info['row_pairs']=suite(tree,work,'row_pairs',['-p','exact-core-engine','--test','row_pairs'])
        args=['-p','exact-core-engine','--no-fail-fast']
        for target in sorted((tree/package/'tests').glob('*.rs')):
            if target.stem not in ('contract','row_pairs','oracle'):
                args.extend(['--test',target.stem])
        info['other_targets']=suite(tree,work,'other_targets',args)
        info['oracle']=suite(tree,work,'oracle',['-p','exact-core-engine','--test','oracle','--','--test-threads=1'])
        info['docs']=suite(tree,work,'doc',['-p','exact-core-engine','--doc'])
    info['dependent']=suite(tree,work,'dependent',['-p','exact-core-products','--no-fail-fast'])
    info['ignored_pairs']=suite(tree,work,'ignored_pairs',['-p','exact-core-engine','--test','row_pairs','--','--ignored'])
    return info
