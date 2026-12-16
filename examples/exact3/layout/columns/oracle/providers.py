"""Reject compiler errors, incomplete runs and skipped tests, even for mutants."""
import json
from pathlib import Path
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]/'shared'))
import stage


def validate(report, paths, fail, code):
    assert report['test_report_version'] == 2 and not report['entry_errors'], str(report)[:1000]
    entries = report['entries']
    assert [entry['path'] for entry in entries] == paths
    assert code == int(fail) and report['ok'] == (not fail)
    assert all(entry['status'] == 'complete' and entry['tests'] for entry in entries)
    statuses = [t['status'] for entry in entries for t in entry['tests']]
    assert statuses.count('passed') == report['passed']
    assert statuses.count('failed') == report['failed']
    assert report['failed'] + report['passed'] == len(statuses)
    assert bool(report['failed']) == fail and len(report['arms']) == 3

def exercise(run, dest, laser, names):
    stage.stage(dest, 'frame' in names)
    paths = []
    for name in names:
        path = 'consumer_'+name+'.lsrk'
        (dest/path).write_bytes((stage.root/'oracle'/path).read_bytes())
        paths.append(path)
    result = json.loads(run(2, laser, 'test', *paths, '--json', cwd=dest))
    return {entry['path']: len(entry['tests']) for entry in result['entries']}


if __name__ == '__main__':
    def execute(_, *args, cwd):
        p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, text=True)
        validate(json.loads(p.stdout), list(args[2:-1]), False, p.returncode)
        return p.stdout

    with tempfile.TemporaryDirectory() as temp:
        print(exercise(execute, Path(temp), os.environ['LASER'], sys.argv[1:] or ['factory', 'frame']))
