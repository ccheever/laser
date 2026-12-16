"""Collect evidence after the joined library and every group check pass."""
import json
from pathlib import Path
import sys

from join import manifest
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
    joined['shared'] = json.loads((work/'shared.json').read_text())
    # This checks the Wasm entry guards, including unchanged caller memory.
    # Run it on the same linked graph before exporting any group evidence.
    subprocess.run(['node',root/'shared/edges.js'],cwd=work/'shared',check=True)
    joined['shared']['commands'].append('node $crate/shared/edges.js')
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
                if k.startswith('rc_device_'): return 'device'
                return 'producer'
            affected={k:v for k,v in expected.items() if owner(k)==group}
            proof['diagnostics'] = affected
            proof['refused_bypasses'] = {key:integration['refused_bypasses'][key] for key in affected}
            proof['shared'] = joined['shared']
        report[group] = data['rungs']
        outputs[root/group/'evidence.json'] = data
    outputs[root/'evidence.json'] = report
    for path,data in outputs.items():
        path.write_text(json.dumps(data,indent=2)+'\n')


if __name__=='__main__':
    publish(Path(sys.argv[1]))
