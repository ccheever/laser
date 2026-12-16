"""Publish per-suite observations from the same linked build as the root report."""
import hashlib
import json
import os
import re
from pathlib import Path


SUITES = {
    'archive': ('archive', 'targets'),
    'origin': ('trust_recovery_edges', 'trust_publish_origin_tests'),
    'client': ('confined_and_http', 'trust_confined_paths'),
    'catalog': ('catalog_tests', 'catalog_anchor_tests'),
    'publish': ('ledger_tests', 'publish_tests', 'qualification'),
}


def save_cases(root, work, report, entries):
    toolchain = [e for e in entries if e['command'].endswith('-p exact-toolchain')]
    if not toolchain or 'archive_cases' not in toolchain[0]:
        return
    assert len(toolchain) == 1
    result = toolchain[0]
    shared = {k: report[k] for k in ('compiler', 'rust', 'host', 'source_sha256', 'modules')}
    shared.update(command=result['command'], artifact_sha256=result['artifact_sha256'],
                  joined_tests=result['passed'], failed=result['failed'], symbols=result['symbols'],
                  unreached=result['unreached'], controls=result['binding_controls'])
    observed = result['archive_cases']
    # Keep the Python run separate from the original Rust test count.
    name = 'archive-hourly_origin_retains_complete_records_and_shared_parts.log'
    output = (work / 'case-logs' / name).read_text(errors='replace')
    count = re.search(r'Ran (\d+) tests? in ', output)
    skipped = re.search(r'OK \(skipped=(\d+)\)', output)
    assert count, output[-500:]
    for group, suites in SUITES.items():
        data = dict(shared)
        data['separate_cases'] = {k: observed[k] for k in suites}
        if group == 'archive':
            test = Path(os.environ['RUST_TREE']) / 'toolchain/tests/pack_test.py'
            data['pack_test_sha256'] = hashlib.sha256(test.read_bytes()).hexdigest()
            data['pack_suite'] = dict(total=int(count[1]), skipped=int(skipped[1]) if skipped else 0)
        path = root / 'oracle/rechecks' / group / 'case-replay.json'
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data, indent=2) + '\n')
