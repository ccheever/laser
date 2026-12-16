"""Refuse incomplete runs even when the failed-test count is zero."""
import json, os, subprocess, sys
from pathlib import Path

def test(path):
    raw = subprocess.check_output([os.environ['LASER'], 'test', path, '--json'])
    report = json.loads(raw)
    assert report['ok'] and report['failed']==report['entry_errors']==0
    entry, = report['entries']
    assert Path(entry['path']).resolve()==path.resolve() and entry['status']=='complete'
    names = [row['name'] for row in entry['tests'] if row['status']=='passed']
    assert len(set(names))==len(entry['tests'])==report['passed']>0
    assert set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    print(f"3-arm parity test {path}: {len(names)}/{len(names)} passed ({', '.join(report['arms'])})")

if __name__=='__main__':
    test(Path(sys.argv[1]))
