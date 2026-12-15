"""Collect evidence after the joined library and every group check pass."""
import json
from pathlib import Path
import sys

from join import manifest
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
    joined['coverage_by_rung'] = counts
    integration = report['rungs']['3']
    integration['trace_summary'] = check(work)
    integration['direct_probes'] = direct(work, integration['refused_bypasses'])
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
        report[group] = data['rungs']
        outputs[root/group/'evidence.json'] = data
    outputs[root/'evidence.json'] = report
    for path,data in outputs.items():
        path.write_text(json.dumps(data,indent=2)+'\n')


if __name__=='__main__':
    publish(Path(sys.argv[1]))
