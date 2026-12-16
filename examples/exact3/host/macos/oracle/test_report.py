"""Check every selected test in the v2 report, including negative controls."""
from collections import Counter
from pathlib import Path
import re


def completed(report, path, mutant=False, selected=None):
    assert report['test_report_version']==2 and report['entry_errors']==0
    assert report['ok'] is (not mutant)
    entry,=report['entries']
    assert entry['path']==str(selected or path) and entry['status']=='complete',entry.get('error')
    expected=re.findall(r'^(?:pub )?fn (test_\w+)\(',Path(path).read_text(),re.M)
    assert expected and Counter(t['name'] for t in entry['tests'])==Counter(expected)
    counts=Counter(t['status'] for t in entry['tests'])
    assert counts==Counter(passed=report['passed'],failed=report['failed'])
    assert bool(report['failed'])==mutant and report['fuel_exhausted']==0 and len(report['arms'])==3
    return report
