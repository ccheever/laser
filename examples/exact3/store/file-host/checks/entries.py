"""Audit the v2 report for all twelve positive group replays in one invocation."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, 'oracle')
import run
import verified


def main():
    sources = {}
    with open('GROUPS.tsv') as stream:
        for row in csv.DictReader(stream, delimiter='\t'):
            name = row['group']
            assert verified.valid(name), 'need a current standalone result for '+name
            folder = run.target if name == 'core' else run.target / 'file_host_groups' / name
            source = folder / 'fh' / 'replay.lsrk'
            expected = json.loads(Path(name, 'evidence.json').read_text())['rung2']['tests']
            assert source.read_text().count('pub fn test_fh_') == expected > 0
            sources[source] = (name, expected)
    command = [os.environ['LASER'], 'test', *sources, '--json', '--native-timeout-ms', '3600000']
    result = json.loads(subprocess.check_output(command))
    assert result['ok'] and result['test_report_version'] == 2 and not result['entry_errors']
    assert set(result['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}
    assert [Path(row['path']) for row in result['entries']] == list(sources)
    report = dict(compiler_pin=run.pin, compiler_sha256=run.evidence['compiler_sha256'],
                  version=result['test_report_version'], arms=result['arms'], groups={})
    for entry in result['entries']:
        source = Path(entry['path'])
        name, count = sources[source]
        assert entry['status'] == 'complete' and len(entry['tests']) == count
        assert all(test['status'] == 'passed' for test in entry['tests'])
        report['groups'][name] = dict(sha256=hashlib.sha256(source.read_bytes()).hexdigest(),
                                      status=entry['status'], passed=count)
    assert result['passed'] == sum(n for _, n in sources.values())
    report['passed'] = result['passed']
    Path('entries.json').write_text(json.dumps(report, indent=2)+'\n')
    print('Complete entries', len(sources), 'tests passed', result['passed'])


if __name__ == '__main__':
    main()
