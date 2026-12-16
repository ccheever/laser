from pathlib import Path as P
from adapter.install import install, tree_copy, write, package, modules
import os, re, subprocess, json, sites

def suite(tree,work,label,args,projection=False):
    cmd=['cargo','test','--offline','--locked',*args]
    print(*cmd,flush=True)
    log=work/(label+'.log')
    env=os.environ.copy()
    calls=log.with_suffix('.calls')
    calls.unlink(missing_ok=True)
    bypass=label.startswith("bypass_")
    tracked=bypass or label in ('comparison','work_native') or label in ('library','row_pairs','ignored_pairs','native_pairs','native_ignored','native_kept')
    if tracked and not bypass:
        sites.check(sites.read(tree),projection)
        from entry_builds import check_binding, verify_instrumentation
        from adapter.install import bindings
        ops={op for calls in json.loads(P('oracle/sites.json').read_text()).values() for op,_ in calls}
        generated=bindings(work/'abi')
        verify_instrumentation(generated,work/'abi')
        check_binding((tree/package/'publish-k/lib.rs').read_text(),generated,ops)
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
    if result.returncode:
        info['failed_tests']=sorted(re.findall(r'^test (.+?) \.{3} FAILED$',out,re.M))
        info['diagnostics']=[list(m) for m in re.findall(r'^error\[([^]]+)\]: (.+)\n\s*--> (.+)$',out,re.M)]
        info['failed_targets']=sorted(set(re.findall(r'could not compile `exact-core-engine` \(test "([^"]+)"\)',out)))
        info['errors']=sorted(re.findall(r'^error(?:\[[^]]+\])?: (.+)$',out,re.M))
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
            if os.environ.get('CE_CHECK_ENTRIES')=='1':
                sites.exercise(tree,work,label,entries,log)
    if label=='library':
        info['owned_cases']=[line.split(' ...')[0][5:] for line in out.splitlines()
            if line.startswith(('test kept_tests::','test publisher::')) and line.endswith(' ... ok')]
    print({k:v for k,v in info.items() if k not in ('observed','owned_cases')},flush=True)
    return info

def check(rust,work,abi):
    tree=tree_copy(rust,work)
    os.environ['CE_CHECK_ENTRIES']='1'
    (work/'early-returns.json').unlink(missing_ok=True)
    for path in [P('Cargo.lock'),package/'Cargo.toml',*(package/f'src/{name}.rs' for name in modules)]:
        write(tree/path,(rust/path).read_text())
    tests=tree/package/'tests/ce_publisher_capture.rs'
    source=P('oracle/stock.rs').read_text()
    write(tests,source)
    path=work/'stock.tsv'
    path.unlink(missing_ok=True)
    os.environ['CE_TRACE']=str(path)
    args=['-p','exact-core-engine','--test','ce_publisher_capture','--features','development']
    info={}
    bits=path.with_suffix('.geometry')
    bits.unlink(missing_ok=True)
    info['stock']=suite(tree,work,'reference',args)
    original=path.read_text() if path.exists() else None
    reference=bits.read_bytes() if bits.exists() else None
    bits.unlink(missing_ok=True)
    info['stock_contract']=suite(tree,work,'stock_contract',['-p','exact-core-engine','--test','contract'])
    install(rust,tree,abi)
    (work/'sites-result.json').write_text(json.dumps(sites.controls(tree,rust),indent=2)+'\n')
    path.unlink(missing_ok=True)
    info['comparison']=suite(tree,work,'comparison',args)
    info['equal']=bool(original and path.exists() and path.read_text()==original==P('oracle/deltas.txt').read_text())
    info['geometry_equal']=bool(reference and bits.exists() and bits.read_bytes()==reference==P('oracle/geometry.txt').read_bytes())
    info['equal'] &= info['geometry_equal']
    if info['equal']:
        info['vectors']=original.splitlines()
    tests.unlink()
    info['engine']=suite(tree,work,'engine',['-p','exact-core-engine','--no-fail-fast'])
    # A Cargo build error can prevent all other binaries from running.
    # Always run the individual targets and compare the actual failure set.
    info['contract']=suite(tree,work,'contract',['-p','exact-core-engine','--test','contract'])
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

def regression_failures(results):
    # Only an independently reproduced contract failure can be a baseline.
    # Include all diagnostic text, test names, target names and coordinates.
    stock=results['stock_contract']
    keys=('exit','errors','diagnostics','failed_tests','failed_targets')
    def same(item):
        return all(stock.get(key)==item.get(key) for key in keys)
    allowed=set()
    if (stock['exit']==101 and stock.get('failed_targets')==['contract']
            and len(stock['diagnostics'])==1 and not stock['failed_tests']
            and stock['diagnostics'][0][0]=='E0063'
            and stock['diagnostics'][0][1]=='missing field `clipboard` in initializer of `Links`'
            and stock['diagnostics'][0][2].endswith('core-link/tests/fixtures/body.expr:1:1')
            and len(stock['errors'])==2 and same(results['engine']) and same(results['contract'])):
        allowed.update(['stock_contract','engine','contract'])
    return sorted(name for name,item in results.items() if isinstance(item,dict) and
                  item['exit'] and name not in allowed)

def regression_controls(results):
    """A stock failure must never mask a different failure in a sibling target."""
    import copy
    stock=results['stock_contract']
    if not stock['exit']:
        # Healthy stock leaves no allowance, including for the contract itself.
        altered=copy.deepcopy(results)
        altered['contract']['exit']=101
        assert 'contract' in regression_failures(altered)
        return ['nonzero_contract']
    if regression_failures(results):
        return []
    refused=[]
    for key in ['errors','diagnostics','failed_tests','failed_targets','exit']:
        alternate=copy.deepcopy(results)
        if key=='exit':
            alternate['engine'][key]=1
        else:
            alternate['engine'][key].append('injected')
        assert 'engine' in regression_failures(alternate)
        refused.append(key)
    alternate=dict(results,library=dict(results['library'],exit=101,failed_tests=['injected']))
    assert regression_failures(alternate)==['library']
    return refused+['library']
