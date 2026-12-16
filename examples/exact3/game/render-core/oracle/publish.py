"""Collect evidence after the joined library and every group check pass."""
import json
from pathlib import Path
import sys

from aggregate import manifest
import subprocess
from adapter.routes import check, direct


def publish(work):
    root = Path.cwd()
    groups, counts = manifest()
    report = json.loads((work/'schedule.json').read_text())
    joined = report['joined'] = json.loads((work/'joined.json').read_text())
    assert set(groups) == {'schedule', *joined['group_checks']}
    # A promotion may follow the successful run. Check the exact source
    # identity before aligning the reported totals with the current ledgers.
    staged = work/'examples/exact3/game/render-core'
    for name in joined['sources']:
        assert (staged/name).read_bytes() == (root/name).read_bytes(), name
    for path in (root/'vendor').rglob('*.lsrk'):
        assert (staged/path.relative_to(root)).read_bytes() == path.read_bytes(), path
    # Sibling contracts are checked separately from the linked library.
    # A newer handoff needs its own run even if production is unchanged.
    sibling = Path('shared/contracts')
    def contents(folder):
        return {p.name:p.read_bytes() for p in (folder/sibling).iterdir()
                if p.suffix in ('.lsrk', '.tsv')}
    checks = work
    if contents(staged) != contents(root):
        from tempfile import mkdtemp
        checks = Path(mkdtemp(prefix='handoff.',dir=work))
        subprocess.run([sys.executable,root/'oracle/contracts.py',checks], check=True)
    joined['contracts'] = json.loads((checks/'contracts.json').read_text())
    joined['shared'] = json.loads((work/'shared.json').read_text())
    # This checks the Wasm entry guards, including unchanged caller memory.
    # Run it on the same linked graph before exporting any group evidence.
    subprocess.run(['node',root/'shared/edges.js'],cwd=work/'shared',check=True)
    joined['shared']['commands'].append('node $crate/shared/edges.js')
    joined['shader_stream'] = json.loads((work/'stream/result.json').read_text())
    joined['coverage_by_rung'] = counts
    integration = report['rungs']['3']
    integration['trace_summary'] = check(work)
    integration['direct_probes'] = direct(work, integration['refused_bypasses'])
    expected = {
        'rc_registration_set':'displayed tick and phase: None',
        'rc_uniform_publish':'displayed tick and phase: None',
        'rc_registration_has':'one time field per requester',
        'rc_splice_time':'one time field per requester',
        'rc_displayed_tick':'displayed tick and phase: Some([0, 0, 0, 0])'
    }
    for name in ('rc_deadline_first','rc_deadline_resume','rc_deadline_admit','rc_hook_install'):
        expected[name]='the producer deadline includes tick five only'
    for name in ('rc_zero_enable','rc_zero_lookup','rc_zero_begin'):
        expected[name]='zero_base must emit first_instance == 0'
    for name in ('rc_emit_pull','rc_emit_batch'):
        expected[name]='seeded baseline without zero_base must emit a nonzero first_instance span'
    expected['rc_emit_request']='zero_base must emit first_instance == 0'
    expected['rc_zero_publish']='scratch offset must be 256-byte aligned'
    expected['rc_view_cached']='right: [[0, 1], [0, 1]]'
    expected.update(rc_view_begin='view buffers',rc_view_pair='pose pair',rc_view_motion='motion')
    expected['rc_pipe_requests']='index out of bounds: the len is 0 but the index is 0'
    expected['rc_prepare_layout']='made above'
    expected['rc_present_level']='texture byte layout'
    expected['rc_present_depth']='left: 0'
    expected['rc_prepare_pose']='command 20: buffer usage or bounds'
    expected['rc_prepare_mirror']='command 12: buffer usage or bounds'
    expected['rc_lazy_take']='0 pipelines made, where only the drawn one is'
    expected['rc_lazy_hint']='right: [[112, 114, 101, 102, 101, 114, 114, 101, 100]'
    expected['rc_hint_order']='left: [[118, 101, 114, 116, 101, 120], [112'
    expected['rc_device_policy']='left: []'
    expected['rc_pipe_select']='pipeline depth mismatch'
    expected['rc_sampling_release']='must be destroyed once'
    expected['rc_name_find']='within(normal)'
    expected['rc_sampling_equal']='left: (32, 4, 4)'
    expected['rc_msaa_action']='fresh views left'
    for name in ('rc_msaa_seen','rc_msaa_target'):
        expected[name]='visits in 8 frames'
    expected['rc_device_retarget']='generation 3 is no later than 2'
    expected['rc_slot_find']='producer was not synced'
    expected.update(rc_payload_issue='which it does not hold',
                    rc_payload_retire='payload generations exhausted',
                    rc_payload_vacant='payload generations exhausted')
    assert set(expected) <= set(integration['refused_replacements'])
    for name,message in expected.items():
        assert message in (work/('replace-'+name+'.log')).read_text(), name
    integration['diagnostics'] = expected
    cases = dict(integration['group_cases'])
    cases['storage'] = dict(integration['storage_cases'], order=integration['order_queries'],
                            pose_ends_readback=integration['pose_ends_readback'])
    assert set(cases) == set(joined['group_checks'])
    outputs = {}
    for group,results in cases.items():
        data = json.loads((staged/group/'evidence.json').read_text())
        for key in ('compiler','exact3','rustc'):
            assert data[key] == report[key], (group, key)
        proof = data['rungs']['3'] = {
            name:integration[name] for name in
            ('archive_sha256','programs','packages','exact_game_post_selected')
        }
        proof.update(cases=results,command='./check.sh at render-core root')
        if group in ('producer','records','sync','device'):
            def owner(k):
                if k.startswith('rc_slot_'): return 'sync'
                if k.startswith('rc_payload_'): return 'records'
                if k.startswith(('rc_device_', 'rc_zero_', 'rc_emit_', 'rc_view_', 'rc_msaa_',
                                 'rc_name_', 'rc_sampling_', 'rc_lazy_', 'rc_hint_', 'rc_pipe_', 'rc_present_', 'rc_prepare_')): return 'device'
                return 'producer'
            affected={k:v for k,v in expected.items() if owner(k)==group}
            proof['diagnostics'] = affected
            proof['refused_bypasses'] = {key:integration['refused_bypasses'][key] for key in affected}
            proof['shared'] = joined['shared']
        report[group] = data['rungs']
        if group != 'device':
            # Keep the lane's standalone probes in place across merges.
            joined.setdefault('rechecks',{})[group] = {
                k:v for k,v in data.items() if k!='rungs'
            }
        else:
            outputs[root/group/'evidence.json'] = data
    outputs[root/'evidence.json'] = report
    for path,data in outputs.items():
        path.write_text(json.dumps(data,indent=2)+'\n')


if __name__=='__main__':
    publish(Path(sys.argv[1]))
