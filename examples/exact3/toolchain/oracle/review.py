"""Verify saved group inputs and show the outstanding integration failures."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import sys
import tempfile

from adapter.audit import CONTRACT
from case_reports import SUITES
from preflight import validate
from joined import whole_crate
from scope import check_receipt, scope, seam_table
from production import assemble
from source import plan, groups
from seed_cache import fingerprint, proof


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def verify_graph(root, report, selected=None, rotation=False):
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        source = whole_crate(root, work) if rotation else assemble(root, work, selected)
        assert report['source_sha256'] == sha(work/'xtc.lsrk'), selected
        for name, digest in report.get('modules', {}).items():
            assert sha(work/name) == digest, (selected, name)
        two = report['rungs']['2']
        if rotation:
            return
        group = next(iter(selected)) if selected else 'joined'
        if group == 'signing':
            # The role replay alone also exposes the private threshold helper.
            with (work/'trust_role.lsrk').open('a') as f:
                f.write('\n'+(root/'signing/oracle/role_test.lsrk').read_text())
            source = source.replace('import xtc_apply_role', 'import xtc_apply_role, xtc_role_probe')
        n = two.get('mutations_refused', two.get('refused'))
        assert two.get('cached_mutations', n) == n, group
        assert two['mutation_inputs_sha256'] == fingerprint(root, group, work, source), group
        assert two['mutation_commands_sha256'] == proof(report['rungs'], n), group


def review(root):
    inputs = scope(root, Path(os.environ['RUST_TREE']))
    expected = validate(root)
    combined = read(root/'combined.json')
    linked = read(root/'evidence.json')
    assert inputs == linked['inventory']
    assert combined['joint']['evidence_sha256'] == sha(root/'evidence.json')
    assert combined['joint']['source_sha256'] == linked['source_sha256']
    assert combined['types_sha256'] == sha(root/'types.lsrk')
    assert combined['compiler'] == linked['compiler'] == (os.getenv('K_PIN') or os.environ['LASER_PIN'])
    assert combined['rust'] == linked['rust'] == os.environ['EXACT3_PIN']
    for key in ('LASER', 'LASER_LEAN_CHECK'):
        assert combined['tools_sha256'][key] == sha(Path(shutil.which(os.environ[key]))), key
    assert linked['compiler_sha256'] == combined['tools_sha256']['LASER']
    assert linked['rungs']['2']['passed']
    assert combined['seams'] == seam_table(root)
    from sweep_inputs import verify
    assert combined['pinned_samples'] == verify(root)
    records = combined['records']
    assert records['records'] == records['local_row_copies'] == records['wasm_local_row_copies'] == 26
    assert records['native_row_copies'] == 26 and records['empty_row_refusals'] == 52
    shared = read(root/'shared/evidence.json')
    assert not combined['shared']['exit'] and shared['passed']
    assert combined['shared']['evidence_sha256'] == sha(root/'shared/evidence.json')
    assert shared['compiler'] == linked['compiler'] and shared['rust'] == linked['rust']
    for name, digest in shared['modules'].items():
        assert sha(root/'shared'/name) == digest, name
    from scope import published, published_receipt
    assert linked['published']=={f.name:published_receipt(f,linked) for f in published(root)}
    impact=linked['rungs']['2']['payload_impact']
    bridge = root/'oracle/adapter/payload.rs'
    assert impact['adapter_sha256']==sha(bridge) and impact['driver_sha256']==sha(root/'oracle/impact.py')
    assert impact['entries']==impact['refused']==re.findall(r'^pub fn (\w+)\(',bridge.read_text(),re.M)
    order=linked['rungs']['2']['entry_order']
    assert order['driver_sha256']==sha(root/'oracle/entry_order.rs')
    assert order['stats']>=1_000_000 and order['stats']==order['trees']+order['reads']
    assert order['link_refusals']>0
    verify_graph(root, linked)
    print('Rust files', inputs['ledger_rows'], 'by rung', inputs['coverage'])
    assignments = {r["group"]:r["state"] for r in groups(root)}
    sources = plan(root)
    assert sources.keys() == combined['groups'].keys()
    owners = {}
    for name, paths in sources.items():
        group = root/name
        item = combined['groups'][name]
        assert item['landed'] and not item['exit'], name
        assert item['sources'] == {str(p.relative_to(root)): sha(p) for p in paths}, name
        for path in paths:
            for symbol in re.findall(r'^pub fn (xtc_\w+)\(', path.read_text(), re.M):
                owners[symbol] = name
        receipt = root/linked[name]['file']
        assert receipt in (group/'evidence.json',root/'oracle/rechecks'/name/'evidence.json'), name
        assert item['state'] == assignments[name], name
        digest = check_receipt(group, None, linked['compiler'], linked['rust'], expected.get(name),receipt)
        assert digest == item['evidence_sha256'] == linked[name]['sha256'], name
        assert sha(group/'coverage.csv') == item['coverage_sha256'] == linked[name]['coverage_sha256'], name
        data = read(receipt)
        assert linked[name]['passed'] and data['rustc'] == linked['rustc'], name
        verify_graph(root, data, None if name == 'rotation' else {name}, name=='rotation')
        oracle = (root if name == 'payload' else group)/'oracle'
        two = data['rungs']['2']
        assert two['sha256'] == sha(oracle/'vectors.jsonl'), name
        if name == 'payload':
            assert two['directories_sha256'] == sha(oracle/'directories.jsonl')
            assert data['coverage_sha256'] == sha(group/'coverage.csv')
            loan = two['file_loan']
            assert loan['driver_sha256'] == sha(root/'oracle/loan.rs')
            assert loan == linked['rungs']['2']['file_loan']
            if os.name=='posix' and sys.maxsize>2**32:
                assert loan['comparisons']==5 and loan['largest']==2**32-1
            for field in ('unicode_debug', 'vectors', 'directories_sha256', 'sha256', 'generated', 'mutations_refused'):
                assert two[field] == linked['rungs']['2'][field], field
        for field, path in [('mutations_sha256', 'seeds.json'), ('seeds_sha256', 'seeds.json'),
                            ('witnesses_sha256', 'witnesses.json')]:
            if field in two:
                assert two[field] == sha(oracle/path), (name, field)
        print(name, two['three_arm'], 'three-arm comparisons,',
              two.get('mutations_refused', two.get('refused')), 'mutations refused')

    crate, dependent = linked['rungs']['3']['commands']
    controls = crate['binding_controls']
    assert controls['positive'] == controls['single_omissions'] == len(CONTRACT)
    assert controls['all_skipped'] == controls['stale_artifacts'] == 1
    assert all(n > 0 for n in crate['symbols'].values())
    assert set(crate['unreached']) == CONTRACT - crate['symbols'].keys()
    assert set(crate['symbols']) <= CONTRACT
    if 'archive_cases' not in crate:
        print('No isolated cases', crate.get('archive_case_error', 'toolchain suite failed'))
    else:
        cases = crate['archive_cases']
        assert sum(row['passed'] for row in cases.values()) == crate['passed']
        for suite, row in cases.items():
            assert len(row['calls']) == row['passed'] and all(row['calls'].values()), suite
            assert not row['unreached_cases'], suite
        for group, suites in SUITES.items():
            observed = read(root/'oracle/rechecks'/group/'case-replay.json')
            for field in ('compiler', 'rust', 'host', 'source_sha256', 'modules'):
                assert observed[field] == linked[field], (group, field)
            for field in ('symbols', 'unreached', 'failed', 'artifact_sha256'):
                assert observed[field] == crate[field], (group, field)
            assert observed['separate_cases'] == {s: cases[s] for s in suites}, group
    for result in (crate, dependent):
        print(result['command'], result['passed'], 'passed,', result['failed'], 'failed,',
              sum(result['symbols'].values()), 'completed K calls')
        print('Stock comparison',result['matches_stock'],result['stock']['failures'])
        if result['matches_stock']:
            assert result['stock']['complete'] and result['stock']['failures']==result['failed_names']
            assert all(result[k]==result['stock'][k] for k in ('exit','passed','failed','ignored'))
        for failure in result['failures']:
            print(failure)
    for symbol in sorted(crate['unreached']):
        print(owners[symbol], 'unreached', symbol)
    print('Combined failures', combined['failures'])
    return (combined['passed'] and not combined['failures'] and linked['passed']
            and 'archive_cases' in crate and not crate['unreached'] and crate['matches_stock'] and dependent['matches_stock'])


if __name__ == '__main__':
    sys.exit(0 if review(Path(__file__).resolve().parents[1]) else 1)
