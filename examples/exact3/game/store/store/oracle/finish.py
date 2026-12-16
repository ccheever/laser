"""Bind the scoped evidence to both the joined build and each Rust test."""
import json
import os
from pathlib import Path
import sys

from cases import compare
import answers
import release


def finish(here, rust, scratch, audit):
    work = scratch/'scratch'
    stage = scratch/'laser/examples/exact3/game/store'
    build = work/'store-joined-check'
    fresh = json.loads((stage/'evidence.json').read_text())
    assert not fresh['failures'] and fresh['groups']['store']['check']=='passed'
    assert all((stage/'store'/p).read_bytes()==(here/p).read_bytes() for p in (
        'oracle/history.py','oracle/arithmetic.py','oracle/arithmetic.rs','oracle/flags.rs',
        'oracle/graph.rs','oracle/history_cases.rs','oracle/schema.py','oracle/adapter/state.py','oracle/adapter/graph.py',
        'oracle/replay.lsrk','oracle/adapter.py','oracle/adapter/column.py',
        'oracle/probes.tsv','oracle/mutations.tsv','oracle/observe.rs','oracle/pages.rs'))
    pairs = compare(here, rust, scratch.parent/'stock.log', work)
    substitutions = answers.check(here,rust,work)
    optimized = release.check(here,rust,work)
    os.chdir(here.parent)
    sys.path[0] = str(here.parent/'oracle')
    from section import verify
    import run
    writers = run.manifest()
    prod = run.join(p for p in run.sources(writers) if p.as_posix() not in run.NATIVE)
    assert run.digest(prod)==fresh['source_sha256']
    raw = Path('oracle/base/vectors.csv').read_text()
    raw += ''.join(p.read_text() for p in sorted(Path('.').glob('*/oracle/vectors.csv')))
    assert run.digest(raw)==fresh['rung2']['sha256']
    assert (build/'vectors.csv').read_text()==raw
    # Account for newly replayed files only after comparing every test.
    fresh['groups']['store']['coverage']=writers['store']['coverage']
    verify('store',fresh)
    path = here/'evidence.json'
    report = json.loads(path.read_text())
    byte = json.loads((here/'byte-evidence.json').read_text())
    miri = json.loads((here/'miri.json').read_text())
    assert fresh['compiler_pin'] in byte['compiler'] and fresh['rust_pin']==byte['rust_pin']
    assert byte['session']=='passed' and byte['tests']==byte['wasm']>0
    for arm in ('stock','adapted'):
        assert miri[arm+'_lending_refuses_its_current_row']=='passed'
        assert miri[arm+'_seeded_current_copy_aliases_a_live_writer']=='UB detected'
    cases = json.loads((here/'cases.json').read_text())
    assert audit['compiler_pin']==fresh['compiler_pin']
    cached=fresh['rung2'].get('mutation_cache')
    portable=json.loads((here/'portable-mutations.json').read_text())
    assert portable['rejected']==fresh['rung2']['rejected']
    if cached: assert cached==portable['inputs']
    report['portable_mutations']=dict(details='portable-mutations.json',cached=bool(cached),
         compiler=portable['inputs']['pin'],refused=len(portable['rejected']))
    assert set(substitutions['stock_substitutions'])==set(report['rung3']['rejected_bypasses']) | {
        'schema.'+name for name in substitutions['schema_controls']} | {
        'history.'+name for name in substitutions['history_controls']}
    assert audit['contracts']['history']==json.loads((build/'history-proof.json').read_text())
    report.update(sweep=dict(totals=audit['totals'], contracts=audit['contracts'],
                             command='./check.sh audit', inputs_sha256=audit['inputs_sha256'],
                             details='seam-mutations.json'),
                  substituted=substitutions, release_cases=optimized,
                  byte_column=byte, case_replay=dict(paired=pairs, stock=cases['stock'],
                  commands=cases['commands'], details='cases.json', miri=miri),
                  shared_totals=fresh['totals'], production_sha256=fresh['source_sha256'])
    path.write_text(json.dumps(report,indent=2)+'\n')
    print(report['coverage'], pairs)
