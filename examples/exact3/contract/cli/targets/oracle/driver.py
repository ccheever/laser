"""Build the Rust oracle and replay harvested calls using the same group join."""
from collections import Counter
import re
import json
import shutil
import sys

import check as c
from adapter.install import install
from join import join

cli, here, oracle, work = c.cli, c.here, c.oracle, c.work
env, run, laser = c.env, c.run, c.laser
tree = work/'tree'
cargo = ['cargo','test','--offline','--locked','--no-fail-fast','-p','contract']
suite = cargo+['-p','exact-agent-mcp','--','--test-threads=2']
stock = here.parent/'oracle/adapter/integrate.py'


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
    calls = run(2,'trace',cargo+['--test','preflight','--','local::','providers::','--test-threads=1'],tree)
    expected = []
    for group in ('local','providers'):
        rs = (cli/f'tests/preflight/{group}.rs').read_text()
        expected += [group+'::'+name for name in re.findall(r'#\[test\]\s*fn (\w+)\(', rs)]
    assert len(expected)==22 and all('test '+name+' ... ok' in calls for name in expected)
    c.evidence['assigned'] = sorted(expected)
    recorded = [line.split('\t', 2) for line in dest.read_text().splitlines()]
    c.evidence['assigned_calls'] = dict(Counter(kind for name,kind,data in recorded))
    c.evidence['by_test'] = {name:dict(Counter(kind for test,kind,data in recorded if test==name))
                             for name in sorted(expected)}
    c.save()
    assert all(c.evidence['by_test'].values()), 'case missing a trace'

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
    env['RUSTC_WRAPPER'] = str(stock.parent/'compiler.py')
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


def check():
    source = join(here,work)
    (work/'targets.lsrk').write_text(source)
    run(1, 'lean', [laser, 'build', 'targets.lsrk', '--release', '--lean', '--emit-abi',
                      'abi', '--static-lib', 'libtargets.a'])
    bindings()
    if sys.argv[1:]==['bench']:
        c.reference(True)
        return
    if sys.argv[1:]!=['replay']:
        assert c.reference()==(oracle/'vectors.tsv').read_text()
        run(3,'stock_copy',['python3',stock,'stock'])
        harness()
        run(3,'stock',suite,tree)
        (work/'stock.json').write_text(json.dumps(c.evidence,indent=2)+'\n')
        capture(False)
    cases, names = tests()
    (work/'cases.lsrk').write_text(source+cases)
    run(2,'replay',[laser,'test','cases.lsrk'])
    assert c.evidence['rungs']['2'][-1]['passed']==len(names)
    run(1,'wasm',[laser,'build','cases.lsrk','--release','--lean','--target=wasm32',
                  *[a for n in names for a in ('--wasm-export', 'laser_'+n)], '-o', 'cases.wasm'])
    run(2,'wasm_replay',['node',oracle/'wasm.js','cases.wasm',*names])
    if not sys.argv[1:]:
        import audit
        audit.audit(cases)
        integrate()
        audit.verify()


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
