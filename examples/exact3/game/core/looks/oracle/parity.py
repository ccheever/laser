"""Require a completed three-arm Laser test entry, including for negative controls."""
import json, subprocess

def check(laser, work, name, *, fault=None, log=None):
    cmd = [laser, 'test', name, '--json', '--native-timeout-ms', '3600000']
    proc = subprocess.run(cmd, cwd=work, text=True, capture_output=True)
    if log:
        log.write_text(proc.stdout + proc.stderr)
    try:
        data = json.loads(proc.stdout)
        entry, = data['entries']
        assert data['test_report_version'] == 2 and not data['entry_errors']
        assert entry['path'] == name and entry['status'] == 'complete'
        assert data['arms'] == ['native-o3','native-asan-ubsan','pilot']
        assert entry['error'] is None and not data['fuel_exhausted'] and not entry['fuel_exhausted']
        tests = entry['tests']
        assert len({t['name'] for t in tests}) == len(tests)
        failed = [t['name'] for t in tests if t['status']=='failed']
        assert tests and len(failed)==data['failed']
        assert data['passed'] == sum(t['status']=='passed' for t in tests) == len(tests)-len(failed)
        if fault is None:
            assert proc.returncode == 0 and data['ok'] and not failed
            print(name, data['passed'], 'passed on three arms', flush=True)
        else:
            assert proc.returncode == 1 and not data['ok'] and any(n.startswith(fault) for n in failed)
        return data['passed']
    except (ValueError, KeyError, AssertionError):
        print(name, proc.returncode, proc.stderr[-1200:], proc.stdout[:1600], flush=True)
        raise
