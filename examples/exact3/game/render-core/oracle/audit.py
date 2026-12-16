"""Validate every claim against the combined run and summarize independent checks."""
from collections import Counter
import csv
import json
import hashlib
import re
from pathlib import Path

from aggregate import manifest
from foreign import inventory as verify_snapshot

GPU_MODULES = {'shared/vendor/gpu/device/shared/'+name+'.lsrk'
               for name in ('handle','shader_key','command')}


def audit_seams(rows, combined, joined):
    by_path = {r['rust_path']: r for r in rows if r['kind']=='src'}
    with Path('SEAMS.tsv').open() as stream:
        entries = list(csv.DictReader(stream, delimiter='\t'))
    with Path('inventory.csv').open() as stream:
        inventory = {r['rust_path']:int(r['rust_lines']) for r in csv.DictReader(stream)}
    prior = sum(inventory[path] for path in by_path)
    seen, waiting = set(), set()
    for entry in entries:
        name = entry['seam']
        assert name and name not in seen, name
        seen.add(name)
        assert entry['kind'] in {'storage','payload','map','object','callback'}
        assert entry['state'] in {'open','published','adopted'}
        paths = entry['rows waiting'].split(',')
        assert len(paths)==len(set(paths))
        assert set(paths)<=by_path.keys()
        count = sum(inventory[path] for path in paths)
        assert prior >= count == int(entry['lines waiting']), name
        prior = count
        waiting.update(paths)
    assert {k for k,v in by_path.items() if v['status']=='partial'} <= waiting
    handoff = joined['contracts']
    from contracts import inventory
    assert handoff['sampled']==inventory()
    lib=Path('shared/contracts')
    assert (lib/'types.lsrk').read_bytes()==Path('types.lsrk').read_bytes()
    from key_contract import modules
    hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
        for folder in (lib,Path('vendor/game/core/shared')) for p in folder.glob('*.lsrk')}
    hashes.update({key:hashlib.sha256(data).hexdigest() for key,data in modules().items()})
    assert handoff['sources']==hashes
    assert set(handoff['tests'])=={p.name for p in lib.glob('*_test.lsrk')}
    for result in handoff['tests'].values():
        assert result['native']==result['wasm']>0 and result['native_arms']==3
    for file in lib.glob('*.lsrk'):
        if file.stem.endswith('_test'):continue
        for symbol in re.findall(r'^pub (?:fn|record) (\w+)',file.read_text(),re.M):
            assert symbol in Path('EXPORTS.md').read_text(),symbol
    proof = joined['shared']
    assert proof['native'] == proof['wasm'] and proof['native']>0
    assert proof['native_arms']==3
    assert proof['sources']=={
        p.name:hashlib.sha256(p.read_bytes()).hexdigest()
        for p in Path('shared').glob('*.lsrk')
    }
    # Every declared shared entry must be documented, linked and exercised.
    # A direct binding witness covers links between two subscribers when
    # the original programs register at most one in a renderer.
    public=Path('EXPORTS.md').read_text()
    exercised=set(combined['refused_bypasses']) | set(combined['direct_probes']['refused'])
    verify_snapshot()
    assert GPU_MODULES <= set(joined['sources'])
    stream = joined['shader_stream']
    assert stream['archive_sha256']==combined['archive_sha256']
    assert stream['frames']==dict(frames=120,commands=1776,size=1146408)
    assert stream['refused']==39
    assert stream['wire_sha256']==json.loads(Path('device/stream/results.json').read_text())['wire_sha256']
    for name,n in [('module_test.lsrk',4),('packet_test.lsrk',72),('install_test.lsrk',1)]:
        result=stream['tests'][name]
        assert result['native']==result['wasm']==n and result['arms']==3
    for name in Path('shared/sources.order').read_text().split():
        path=Path('shared')/name
        assert str(path) in joined['sources'] and str(path) in public, path
        # Upstream public declarations and their tests are pinned by
        # shared/vendor/sources.json and verified above.
        if str(path) in GPU_MODULES: continue
        source=path.read_text()
        for symbol in re.findall(r'^pub (?:fn|record) (\w+)',source,re.M):
            assert symbol in public, symbol
        for entry in re.findall(r'@export_abi\npub fn (\w+)',source):
            assert entry in exercised, entry
    checks={
        'producer::Deadline':{'rc_deadline_first','rc_deadline_admit','rc_deadline_resume'},
        'arrival::Pending':{'rc_hook_install'},
        'records::Payloads':{'rc_payload_vacant','rc_payload_issue','rc_payload_retire'},
        'renderer::producer_of':{'rc_slot_find'},
        'gpu::Gpu':{'rc_device_retarget'},
    }
    for entry in entries:
        if entry['state']!='open':
            calls=checks.get(entry['seam'],set())
            assert calls <= combined['refused_bypasses'].keys()
            assert calls <= set(combined['refused_replacements'])
            assert calls <= combined['diagnostics'].keys()
    if any(x['seam']=='arrival::Pending' and x['state']=='adopted' for x in entries):
        assert 'rc_hook_pending' in combined['refused_bypasses']
    if by_path['game/render-core/src/time.rs']['status']=='complete':
        calls = {'rc_registration_set','rc_registration_has','rc_uniform_publish',
                 'rc_displayed_tick','rc_splice_time'}
        assert calls <= combined['refused_bypasses'].keys()
        assert calls <= set(combined['refused_replacements'])
        assert 'time.rs' in combined['files']
    calls={name for file in Path('device').glob('zero*.lsrk')
           for name in re.findall(r'@export_abi\npub fn (rc_zero_\w+)',file.read_text())}
    assert len(calls)==11 and calls<=combined['refused_bypasses'].keys()
    assert {'rc_zero_enable','rc_zero_lookup','rc_zero_begin','rc_zero_publish'} <= combined['diagnostics'].keys()
    assert 'zero_base.rs' in combined['files']
    calls={name for file in Path('device').glob('emi*.lsrk')
           for name in re.findall(r'@export_abi\npub fn (rc_emit_\w+)',file.read_text())}
    assert len(calls)==10 and calls<=combined['refused_bypasses'].keys()
    assert {'rc_emit_batch','rc_emit_pull','rc_emit_request'} <= combined['diagnostics'].keys()
    assert 'gpu/emit.rs' in combined['files']
    calls=set(re.findall(r'@export_abi\npub fn (rc_\w+)',Path('device/view_buffers.lsrk').read_text()))
    assert len(calls)==11 and calls<=exercised
    assert {'rc_view_begin','rc_view_pair','rc_view_motion','rc_view_cached'} <= combined['diagnostics'].keys()
    assert 'buffers.rs' in combined['files']
    assert {'rc_sampling_release','rc_name_find','rc_sampling_equal'} <= combined['diagnostics'].keys()
    assert {'rc_pipe_requests','rc_prepare_layout'} <= combined['diagnostics'].keys()
    assert {'rc_prepare_pose','rc_prepare_mirror','rc_present_level','rc_present_depth'} <= combined['diagnostics'].keys()
    assert {'rc_lazy_take','rc_lazy_hint','rc_pipe_select','rc_device_policy','rc_hint_order'} <= combined['diagnostics'].keys()
    for unit in ['resource_map','multisample','sampling','name_index','named','pipeline_state','lazy','preparation','presentation','device_requests','lifecycle']:
        calls=set(re.findall(r'@export_abi\npub fn (rc_\w+)',Path('device',unit+'.lsrk').read_text()))
        assert calls and calls<=combined['refused_bypasses'].keys()
    assert {'rc_msaa_action','rc_msaa_seen','rc_msaa_target'} <= combined['diagnostics'].keys()
    print('Seams',dict(Counter(e['state'] for e in entries)))


def summary():
    groups, counts = manifest()
    root = json.loads(Path('evidence.json').read_text())
    joined = root['joined']
    assert set(joined['group_checks']) == set(groups) - {'schedule'}
    assert set(joined['rechecks']) == set(groups) - {'schedule','device'}
    assert joined['coverage_by_rung'] == {str(k): v for k,v in counts.items()}
    combined = root['rungs']['3']
    assert not combined['skipped_readbacks'], combined['skipped_readbacks']
    required = {line.split()[0] for line in Path('oracle/adapter/required.tsv').read_text().splitlines()}
    assert required <= combined['refused_bypasses'].keys()
    rows, totals, statuses = [], Counter(), Counter()
    for group in groups:
        folder = Path('.' if group == 'schedule' else group)
        with (folder/'coverage.csv').open() as f:
            claims = list(csv.DictReader(f))
        rows.extend(claims)
        if group == 'schedule':
            data = root
        else:
            data = json.loads((folder/'evidence.json').read_text())
            if group != 'device':
                for key in ('exact3','compiler','rustc'):
                    assert data[key] == root[key], (group,key)
                data = dict(joined['rechecks'][group],rungs=root[group])
            assert root[group] == data['rungs'], group
            assert data['rungs']['3']['archive_sha256'] == combined['archive_sha256']
        for field in ['exact3','compiler','rustc']:
            assert root[field] == data[field], group
        for claim in claims:
            status, rung = claim['status'], int(claim['rung'])
            statuses[status] += 1
            if status == 'untouched':
                assert not rung and claim['notes']
                continue
            assert status in ('complete','partial','adapter','replayed')
            assert (status == 'replayed') == (claim['kind']=='test'), claim
            assert claim['notes'] and claim['k_paths'] and str(rung) in data['rungs']
            for name in claim['k_paths'].split():
                if name=='vendor/game/mesh/model.lsrk':
                    assert 'gmsh_limit' in combined['refused_bypasses']
                    assert 'producer/pipeline.lsrk' in joined['sources']
                    continue
                assert name in joined['sources'], (claim['rust_path'], name)
        run = data['rungs']['2']
        native = data.get('native_tests', run.get('tests',run.get('native')))
        wasm = data.get('wasm_tests', run.get('wasm'))
        assert native == wasm and native and run.get('arms',run.get('native_arms')) == 3
        inputs = sum((run.get('cases') or run['inputs']).values())
        refused = run.get('mutations',len(run.get('refused',[])))
        assert inputs and refused
        totals.update(rows=inputs, tests=native, directed=refused)
        print(group, inputs, native, refused)
    assert len(rows) == sum(v['src']+v['test'] for v in counts.values())
    audit_seams(rows,combined,joined)
    samples, survivors = Counter(), Counter()
    sites = {}
    for path in Path('.').rglob('kmutate.tsv'):
        with path.open() as f:
            for edit in csv.DictReader(f,delimiter='\t'):
                assert edit['result'] in ('refused','SURVIVED')
                unit = edit['file']
                if unit not in sites:
                    sites[unit] = Path(unit).read_text().splitlines()
                assert edit['was'] in sites[unit][int(edit['line'])-1], edit
                samples[edit['result']] += 1
                if edit['result'] == 'SURVIVED':
                    assert edit['reason'] and edit['reason'] != '-'
                    survivors[tuple(edit.values())] += 1
    # Records and the committed prelude have no executable fault sites.
    assert set(sites) == set(joined['sources'])-GPU_MODULES-{
        'types.lsrk','keys/prelude.lsrk','values/vendor/base/fields.lsrk',
        'values/vendor/base/number.lsrk'}
    with Path('mutation-survivors.tsv').open() as f:
        assert survivors == Counter(tuple(x.values()) for x in csv.DictReader(f,delimiter='\t'))
    print('Status', dict(statuses))
    print('Rungs', counts)
    print('Differential', dict(totals))
    print('Recorded kmutate sample', dict(samples))
    print('Default suite', combined['packages'])
    print('Early returns rejected', len(combined['refused_bypasses']))


if __name__=='__main__':
    summary()
