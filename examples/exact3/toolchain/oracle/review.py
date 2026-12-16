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
from scope import check_receipt, check_differential, scope, seam_table
from production import assemble
from review_sweeps import storage_samples
from source import plan, groups
from seed_cache import fingerprint, proof


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def exported(group):
    source = '\n'.join(p.read_text() for p in group.glob('*.lsrk'))
    return set(re.findall(r'@export_abi\s+pub fn (xtc_\w+)\(', source))


def verify_settle(group, integration, bindings):
    """Keep the extra fixture out of the two unmodified Cargo suites."""
    stock, overlay = integration['supplementary_settle']
    assert (stock['leg'], overlay['leg']) == ('stock', 'overlay')
    assert stock['cases'] == overlay['cases'] == 8
    assert stock['answers_sha256'] == overlay['answers_sha256']
    assert stock['fixture_sha256'] == overlay['fixture_sha256'] == sha(group/'oracle/settle.rs')
    assert not stock.get('symbols') and overlay['symbols']['xtc_admit_step'] > 0
    assert set(overlay['symbols']) <= bindings
    assert integration['overlay_fallback_rejected']
    assert integration['binding_controls']['overlay_sha256'] == sha(group/'oracle/overlay.py')

    suites = integration['commands']
    assert len(suites) == 4
    reached = set()
    for package in ('exact-toolchain', 'exact-cli'):
        original, adapted = [item for item in suites if item['package'] == package]
        assert (original['leg'], adapted['leg']) == ('stock', 'overlay')
        assert not original.get('symbols') and not original['build_errors'] and not adapted['build_errors']
        assert original['command'] == adapted['command'] == 'cargo test --offline --locked --no-fail-fast -p '+package
        for field in ('exit', 'passed', 'failed', 'ignored', 'cases_sha256', 'failures'):
            assert original[field] == adapted[field], (package, field)
        assert set(adapted['unreached']) == bindings - adapted['symbols'].keys()
        reached.update(adapted['symbols'])
    assert reached <= bindings
    assert set(integration['unreached']) == bindings - reached


def verify_storage(group, report):
    controls = report['answer_controls']
    fixture = group/'oracle/answers.rs'
    assert sha(fixture) == controls['sha256']
    names = set(re.findall(r'assert_eq!\((xtc_\w+)\(', fixture.read_text()))
    bindings = exported(group) & CONTRACT
    assert bindings <= names and len(names) == controls['entries']
    assert controls['refused'] == [mode+' '+name for name in sorted(names) for mode in ('skip', 'replace')]
    assert controls['adapter_entries'] == len(bindings)
    assert controls['masked_returns_rejected'] == sorted(bindings)
    verify_settle(group, report['rungs']['3'], bindings)
    assert report['mutation_samples'] == storage_samples(group.parent)
    reference = group/'oracle/reference_inputs.json'
    assert sha(reference) == report['reference_inputs_sha256']
    for name, digest in read(reference).items():
        assert sha(Path(os.environ['RUST_TREE'])/name) == digest, name
    two = report['rungs']['2']
    assert two['native_audit'] == {'read_app_at': 2, 'require_origin': 18, 'sweep': 5}
    for stem, edit in [('cache', 'M8'), ('confined', 'M4'), ('local', 'M10')]:
        sample = two['audit_replay'][stem]
        vectors = (group/'oracle/regressions'/(stem+'.jsonl')).read_bytes().splitlines()
        assert sample['vectors'] == len(vectors) == sample['tests']-1
        assert sample['mutation'] == edit and 1 <= sample['refused_at'] <= len(vectors)
    edges = report['boundary_probes']
    assert edges['passed'] and edges['three_arm'] == edges['wasm32'] and edges['refused'] > 0


def verify_transport_join(root, join, linked):
    """A failed binding audit can still have two complete stock comparisons."""
    assert join['source_sha256'] == linked['source_sha256']
    assert join['commands'][-1]['adapter_sha256'] == sha(root/'oracle/adapter/run.py')
    required = exported(root/'transport')
    missing = set(join['joined_unreached'])
    assert missing <= CONTRACT and len(missing) + join['joined_reached'] == len(CONTRACT)
    results = linked['rungs']['3']['commands']
    assert len(results) == 2
    for name, expected in zip(('exact-toolchain', 'exact-cli'), results):
        item = join[name]
        assert item['matches_stock'] and item['stock']['complete'] and item['stock_call_bytes'] == 0
        assert item['failed_names'] == item['stock']['failures']
        assert item['artifact_sha256'] == expected['artifact_sha256']
        for field in ('exit', 'passed', 'failed', 'ignored'):
            assert item[field] == item['stock'][field]
        calls = item['transport_calls']
        assert set(calls) <= required and all(n > 0 for n in calls.values())
        if name == 'exact-toolchain':
            assert required - calls.keys() == set(item['unreached']) == required & missing
        print('transport', name, item['passed'], 'passed,', item['failed'], 'failed,',
              sum(calls.values()), 'transport calls, matched stock')


def verify_transport(root, report, work, source, n):
    """Check both the group's witness receipt and the lead's build log when present."""
    group = root/'transport'
    saved = root/'oracle/rechecks/transport'
    two = report['rungs']['2']
    assert sha(saved/'impact.json') == two['impact_sha256']
    control = read(saved/'impact.json')
    assert control['passed']
    for field in ('host', 'compiler', 'rust', 'rustc', 'laser', 'source_sha256', 'modules'):
        assert control[field] == report[field], field
    proof = control['rungs']['2']
    names = proof['adapter_entries']
    assert set(names) == exported(group) and len(names) == len(set(names))
    assert len(names) == two['adapter_entries'] == two['stock_substitutions_refused']
    assert len(proof['impact']) == two['controls'] == 4*len(names)
    for name in names:
        for mode in ('skip', 'change', 'probe'):
            result = proof['impact'][mode+' '+name]
            assert (result['exit'], result['result']) in ((101, 'panic'), (0, 'changed vectors'))
        stock = proof['impact']['stock '+name]
        assert stock['result']=='refused: changed K reply lost impact' and len(stock['build_sha256'])==64

    seed = read(saved/'seed-receipt.json')
    assert seed['inputs']['source'] == report['source_sha256']
    assert seed['inputs']['compiler'] == report['compiler'] and seed['inputs']['host'] == report['host']
    for name, digest in seed['inputs']['inputs'].items():
        assert sha(root/name) == digest, name
    for key, value in seed['counts'].items():
        assert two[key] == value, key
    outcomes = [c for c in two['commands'] if 'witness' in c and 'seed' in c]
    assert len(outcomes) == n and len(seed['commands']) == n
    assert seed['counts']['refused'] == n and len(seed['results']) == n
    witnesses = read(group/'oracle/witnesses.json')
    vectors = (group/'oracle/vectors.jsonl').read_bytes().splitlines()
    ids = {hashlib.sha256(raw).hexdigest(): i for i,raw in enumerate(vectors, 2)}
    ids['private'] = 1
    edits = read(group/'oracle/seeds.json')
    assert len(edits) == n
    cached = 'cached_seed_sha256' in two
    for i, edit in enumerate(edits):
        key = hashlib.sha256(json.dumps(edit, separators=(',', ':')).encode()).hexdigest()
        witness = witnesses[key]
        expected = dict(seed=i, witness=witness, expected=f'transport assertion {ids[witness]}')
        cmd = seed['commands'][i]
        assert seed['results'][i] == expected and cmd['exit'] and cmd['command']=='node run.js'
        assert all(cmd[k] == v for k,v in expected.items())
        assert outcomes[i] == (dict(cmd, cached=True) if cached else cmd)
    if cached:
        assert two['cached_seed_sha256'] == sha(saved/'seed-receipt.json') == sha(group/'oracle/seed-receipt.json')
        return False

    # The seed driver reads this host's control report before replacing the
    # owner's seed receipt. A forced refresh removes that input in the mirror.
    inputs = work/'inputs'
    inputs.mkdir()
    for name in ('oracle', 'vendor', 'types.lsrk'):
        (inputs/name).symlink_to(root/name)
    shutil.copytree(group, inputs/'transport')
    shutil.copyfile(saved/'impact.json', inputs/'transport/oracle/impact.json')
    if two['mutation_inputs_sha256'] != fingerprint(inputs, 'transport', work, source):
        (inputs/'transport/oracle/seed-receipt.json').unlink()
        assert two['mutation_inputs_sha256'] == fingerprint(inputs, 'transport', work, source), 'transport'
    return True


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
        if group == 'storage':
            verify_storage(root/group, report)
        if group == 'transport':
            if not verify_transport(root, report, work, source, n):
                return  # The group's pinned inputs and individual witnesses were checked.
        else:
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
        assert item['landed'], name
        assert item['sources'] == {str(p.relative_to(root)): sha(p) for p in paths}, name
        for path in paths:
            for symbol in re.findall(r'^pub fn (xtc_\w+)\(', path.read_text(), re.M):
                owners[symbol] = name
        receipt = root/linked[name]['file']
        assert receipt in (group/'evidence.json',root/'oracle/rechecks'/name/'evidence.json'), name
        assert item['state'] == assignments[name], name
        data = read(receipt)
        if item['exit']:
            assert 'group-'+name in combined['failures'] and not combined['passed']
            assert data['passed'] is False and linked[name]['passed'] is False
            assert data['rungs']['2']['passed'] and data['rungs']['3']['status']=='failed'
            assert sha(receipt) == item['failed_evidence_sha256'] == linked[name]['sha256']
            check_differential(group, data, linked['compiler'], linked['rust'], expected.get(name))
            print(name, 'failed integration:', data['error'][:240])
            for crate in ('exact-toolchain', 'exact-cli'):
                result = data['rungs']['3'].get(crate)
                if result and not result['matches_stock']:
                    print(name, crate, 'stock comparison incomplete or different')
                    for field in ('output.stock', 'output'):
                        for output in result.get(field, []):
                            print(output[-320:])
        else:
            digest = check_receipt(group, None, linked['compiler'], linked['rust'], expected.get(name),receipt)
            assert digest == item['evidence_sha256'] == linked[name]['sha256'] and linked[name]['passed'], name
        assert sha(group/'coverage.csv') == item['coverage_sha256'] == linked[name]['coverage_sha256'], name
        assert data['rustc'] == linked['rustc'], name
        verify_graph(root, data, None if name == 'rotation' else {name}, name=='rotation')
        if name == 'transport' and data['rungs']['3'].get('matches_stock'):
            verify_transport_join(root, data['rungs']['3'], linked)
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
