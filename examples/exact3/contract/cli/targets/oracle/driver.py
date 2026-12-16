"""Build the Rust oracle and replay harvested calls using the same group join."""
from collections import Counter
import re
import json
import shutil
import sys

import check as c
from adapter.install import install
import extensions as extra
import generate
import guard

cli, here, oracle, work = c.cli, c.here, c.oracle, c.work
env, run, laser = c.env, c.run, c.laser
tree = work/'tree'
cargo = ['cargo','test','--offline','--locked','--no-fail-fast','-p','contract']
suite = cargo+['-p','exact-agent-mcp','--','--test-threads=2']
stock = here/'../oracle/adapter/integrate.py'


def harness():
    env['CARGO_TARGET_DIR'] = str(tree/'target')
    fixtures = work.parent.parent/'targets-fixtures'
    fixtures.mkdir(exist_ok=True)
    env['TMPDIR'] = str(fixtures)


def capture(update):
    harness()
    install(work, True)
    dest = work/'trace.tsv'
    dest.write_text('')
    env['TARGETS_CAPTURE'] = str(dest)
    expected = []
    for group in ('local','providers'):
        rs = (cli/f'tests/preflight/{group}.rs').read_text()
        expected += [group+'::'+name for name in re.findall(r'#\[test\]\s*fn (\w+)\(', rs)]
    assert len(expected)==22
    c.evidence['assigned'] = sorted(expected)
    # App::run spawns the CLI. Its worker is named "main" in every
    # process. Attribute the whole interval to the exact case being run.
    by_test={}
    child_calls=0
    observed_calls=Counter()
    for i,name in enumerate(sorted(expected)):
        start=dest.stat().st_size
        out=run(2,'trace_'+str(i),cargo+['--test','preflight','--','--exact',name,'--test-threads=1'],tree)
        assert 'test '+name+' ... ok' in out
        item=c.evidence['rungs']['2'][-1]
        c.suite_counts(item,out)
        assert item['assigned_passed']==item['passed']==1
        with dest.open('rb') as f:
            f.seek(start)
            rows=[line.split('\t',2) for line in f.read().decode().splitlines()]
        assert rows, 'case missing a trace: '+name
        child_calls+=sum(thread=='main' for thread,kind,data in rows)
        by_test[name]=dict(Counter(kind for thread,kind,data in rows))
        observed_calls.update(by_test[name])
    c.evidence.update(by_test=by_test,assigned_calls=dict(observed_calls),child_calls=child_calls)
    c.save()
    run(2,'extra',cargo+['--lib','--','module_targets::','targets_manifest_refusals','--test-threads=1'],tree)
    assert 'targets_boundaries ... ok' in (work/'extra.log').read_text()
    del env['TARGETS_CAPTURE']
    observed = sorted({line.split('\t',1)[1] for line in dest.read_text().splitlines()})
    records = ('\n'.join(observed)+'\n').replace('\t\n','\t-\n')
    path = oracle/'calls.tsv'
    if update:
        path.write_text(records)
    assert path.read_text()==records, 'trace differs from committed calls'
    print(c.evidence['assigned_calls'])


def bindings():
    shutil.copyfile(oracle/'adapter/link.rs',work/'link.rs')
    run(2, 'bindings', ['rustc','--crate-name','cli_k','--edition=2024','--crate-type=rlib',
                         '-O','link.rs','-Lnative=.','-lstatic=targets','-o','libcli_k.rlib'])


def integrate():
    harness()
    install(work, False)
    env['CLI_WORK'] = str(work)
    c.evidence['bypass']=guard.controls(work,cli/'src')
    c.save()
    env['CLI_TARGETS_SRC']=str(tree/'contract/cli/src')
    env['RUSTC_WRAPPER']=str(oracle/'guard.py')
    env['RUSTDOCFLAGS'] = '-L dependency='+str(work)+' --extern cli_k='+str(work/'libcli_k.rlib')
    run(3,'integration',suite,tree)
    result=c.evidence['rungs']['3'][-1]
    baseline=next((x for x in c.evidence['rungs']['3'] if x['name']=='stock'),None)
    if baseline:
        result['additional_failures']=sorted((Counter(result['failures'])-Counter(baseline['failures'])).elements())
        result['same_failures']=result['failures']==baseline['failures']
        c.save()
    assert result['assigned_passed']==22 and result['dependent_passed']==19 and not result['dependent_failed']
    if baseline:
        assert len(baseline['failures'])==baseline['failed']
        assert result['same_failures'] and result['ignored']==baseline['ignored']
        assert result['passed']==baseline['passed'] and result['failed']==baseline['failed']
        assert result['exit']==baseline['exit']
        if result['failed']:
            print('Stock and adapted Cargo each failed',result['failed'],'cases. No new failures.')
    elif result['exit']:
        raise SystemExit('Full Cargo suite failed. See $WORK/integration.log.')


def tests():
    vectors = (oracle/'vectors.tsv').read_text()+(oracle/'calls.tsv').read_text()
    src, names = c.replay(vectors)
    c.evidence['vectors'] = dict(Counter(line.split('\t')[0] for line in vectors.splitlines()))
    return src.expandtabs(2), names


def parity(label,path,names):
    data=json.loads(run(2,label,[laser,'test',path,'--json','--native-timeout-ms','3600000']))
    assert data['ok'] and data['entry_errors']==data['failed']==data['fuel_exhausted']==0
    file,=data['entries']
    assert file['path']==path and file['status']=='complete' and file['error'] is None
    assert sorted(names)==sorted(t['name'] for t in file['tests'] if t['status']=='passed')
    assert set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    assert data['passed']==len(names)==len(file['tests'])
    c.evidence['rungs']['2'][-1].update(passed=data['passed'],total=len(file['tests']),arms=data['arms'])
    c.save()


def check():
    extra.snapshots()
    source = extra.source(work)
    (work/'targets.lsrk').write_text(source)
    run(1, 'lean', [laser, 'build', 'targets.lsrk', '--release', '--lean', '--emit-abi',
                      'abi', '--static-lib', 'libtargets.a'])
    bindings()
    if sys.argv[1:2]==['focus']:
        name=sys.argv[2]
        generate.run(name,256,'--record' in sys.argv)
        (work/'focus.lsrk').write_text(source+extra.cases(name))
        parity('focused','focus.lsrk',re.findall(r'pub fn (test_cli_targets_\w+)\(',extra.cases(name)))
        if '--sweep' in sys.argv:
            extra.sweep(name)
        return
    if sys.argv[1:]==['bench']:
        c.reference(True)
        return
    if sys.argv[1:]!=['replay']:
        assert c.reference()==(oracle/'vectors.tsv').read_text()
        for name in extra.modules():
            generate.run(name,1_000_000)
        run(3,'stock_copy',['python3',stock,'stock'])
        harness()
        run(3,'stock',suite,tree)
        (work/'stock.json').write_text(json.dumps(c.evidence,indent=2)+'\n')
        capture(False)
    cases, names = tests()
    added=''.join(extra.cases(name) for name in extra.modules())
    names+=re.findall(r'pub fn (test_cli_targets_\w+)\(',added)
    (work/'cases.lsrk').write_text(source+cases+added)
    parity('replay','cases.lsrk',names)
    assert c.evidence['rungs']['2'][-1]['passed']==len(names)
    run(1,'wasm',[laser,'build','cases.lsrk','--release','--lean','--target=wasm32',
                  *[a for n in names for a in ('--wasm-export', 'laser_'+n)], '-o', 'cases.wasm'])
    run(2,'wasm_replay',['node',oracle/'wasm.js','cases.wasm',*names])
    if not sys.argv[1:]:
        import mutation_cache
        mutation_cache.check(cases)
        for name in extra.modules():
            extra.sweep(name)
        integrate()


if __name__ == '__main__':
    args = sys.argv[1:]
    if args:
        c.log = work/(args[0]+'.json')
    if args==['reference']:
        assert c.reference()==(oracle/'vectors.tsv').read_text()
    elif args in (['harvest'],['compare']):
        capture(args==['harvest'])
    elif args==['install']:
        baseline=json.loads((work/'stock.json').read_text())
        assert all(baseline[k]==c.evidence[k] for k in ('exact3_pin','compiler_pin','host','rustc'))
        c.evidence['rungs']['3']=baseline['rungs']['3']
        integrate()
    else:
        check()
