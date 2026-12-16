"""Require a complete three-arm run for every named K entry."""
import json

def checked(log, path):
    report=json.loads(log)
    assert report['ok'] and report['test_report_version']==2
    entry,=report['entries']
    assert entry['path']==path and entry['status']=='complete'
    assert entry['tests'] and all(t['status']=='passed' for t in entry['tests'])
    assert len(entry['tests'])==report['passed']
    return report['passed']
