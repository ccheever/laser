"""Additional, independent probes. Never remove or adjust an original assertion."""
from pathlib import Path
import json, os, re


def followthrough(gpu, run, cargo, suite, name, scratch):
    # The stock test unwraps the batched result before trying either path.
    # Keep each subsequent block verbatim, including its own assertions.
    tests=gpu/'wgpu/tests'
    raw=(tests/'timestamps.rs').read_text()
    helpers=raw[:raw.index('#[test]')]
    guard=raw[raw.index('    if !adapter_supports_timestamps()'):raw.index('    let mut batched =')]
    split=raw[raw.index('    let mut split ='):raw.index('    // Zero-pass')]
    empty=raw[raw.index('    let mut empty ='):raw.index('\n}',raw.index('    let mut empty ='))]
    extra=tests/'wg_followthrough.rs'
    probes={'wg_split':split,'wg_empty':empty}
    log=scratch/'followthrough.tsv'
    if name=='adapter':
        log.unlink(missing_ok=True)
        os.environ['WG_CALLS']=str(log)
    try:
        extra.write_text(helpers+''.join(
            f'#[test]\nfn {key}() {{\n'+guard+block+'\n}\n' for key,block in probes.items()))
        suite(name+'_supplement',cargo+['--test',extra.stem,'--','--test-threads=1'])
        if name=='adapter' and log.exists():
            calls=set(log.read_text().splitlines())
            for key in probes:
                assert key+'\twg_start' in calls and key+'\twg_drive' in calls,(key,calls)
            return {key:sorted(row.split('\t')[1] for row in calls if row.startswith(key+'\t')) for key in probes}
        return []
    finally:
        extra.unlink(missing_ok=True)
        os.environ.pop('WG_CALLS',None)


def bypasses(gpu, run, cargo, calls, output):
    # Each successful path must fail when its generated binding returns
    # early. Choose a passing case with the fewest other dependencies.
    artifacts=run(*cargo,'--all-targets','--no-run','--message-format=json',cwd=gpu)
    executables={}
    for line in artifacts.splitlines():
        if not line.startswith('{'): continue
        entry=json.loads(line)
        if not entry.get('executable') or not entry['profile']['test']: continue
        path=entry['executable']
        for case in run(path,'--list',cwd=gpu).splitlines():
            if case.endswith(': test'): executables[case[:-6]]=path
    passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',output,re.M))
    available=passed & set(calls)
    selected={}
    for case in sorted(available,key=lambda c:(len(calls[c]),c)):
        for op in calls[case]: selected.setdefault(op,case)
    # Hardware failures can be the sole caller of a binding. Require the
    # injected early return itself in that case's output as well.
    failed=set(re.findall(r'^test ([\w:]+) \.\.\. FAILED$',output,re.M))
    for case in sorted(failed & set(calls)):
        for op in calls[case]: selected.setdefault(op,case)
    # Blended pipelines are created on unnamed worker threads. This
    # fixture sends them to the workers even if no named call was logged.
    selected.setdefault('wg_blend','blend_constant_matches_arithmetic')
    required=set(Path('oracle/required.txt').read_text().split())
    assert required<=set(selected),sorted(required-set(selected))
    results={}
    try:
        for op,case in sorted(selected.items()):
            os.environ['WG_BYPASS']=op
            result=run(executables[case],case,'--exact','--include-ignored',cwd=gpu,expect=1)
            assert 'WG_BYPASS '+op in result and case+' ... FAILED' in result, (op,case,result[-800:])
            results[op]=case
    finally:
        os.environ.pop('WG_BYPASS',None)
    return results


def pool_spike(gpu,run,cargo,reference):
    path=gpu/'wgpu/src/upload.rs'
    source=path.read_text()
    name='upload::wg_pool_spike'
    args=cargo+['--lib',name,'--','--exact','--nocapture']
    try:
        path.write_text(source+Path('oracle/pool.rs').read_text())
        out=run(*args,cwd=gpu)
        actual=re.findall(r'POOL (\d+)',out)
        assert reference and actual==reference,(actual,reference)
        os.environ['WG_BYPASS']='wg_pool_limit'
        failure=run(*args,cwd=gpu,expect=1)
        assert 'WG_BYPASS wg_pool_limit' in failure and name+' ... FAILED' in failure
        return dict(expected=reference,observed=actual,bypass_refused=True)
    finally:
        os.environ.pop('WG_BYPASS',None)
        path.write_text(source)


def parity(suites):
    def valid(row):
        return (row['status'] == (101 if row['failed'] else 0)
                and row['failed'] == len(row['failures']))

    def agrees(stock, other):
        return (valid(stock) and valid(other) and stock['failures'] == other['failures']
                and stock['passed'] + stock['ignored'] == other['passed'] and not other['ignored'])

    return (all(agrees(suites['stock'], suites[name]) for name in ('observed','adapter'))
            and agrees(suites['stock_supplement'], suites['adapter_supplement'])
            and valid(suites['bake']) and not suites['bake']['failed'])
