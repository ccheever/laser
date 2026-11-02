#!/usr/bin/env python3
"""[observed] Reuse stage 0's unchanged replay wrapper, recording lane load evidence."""
import datetime
import importlib.util
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
spec = importlib.util.spec_from_file_location('stage0_measure', ROOT / 'showcase/checking/measure.py')
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)
measure.RAW = ROOT / 'raw/ck1z'
BUILD_RAW = ROOT.parent / 'sc-cc0-build/raw'

def load():
    progress = BUILD_RAW / 'cc0b/progress.txt'
    evidence = []
    for meta in sorted((BUILD_RAW / 'ck1d').glob('*/*meta.json'), key=lambda p: p.stat().st_mtime)[-8:]:
        statuses = sorted(meta.parent.glob('w*.status.json'))
        evidence.append({'path': str(meta), 'mtime': meta.stat().st_mtime,
                         'meta': json.loads(meta.read_text()),
                         'completed_status_files': [str(p) for p in statuses]})
    return {'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
            'side_build': progress.read_text() if progress.exists() else 'absent',
            'ck1d_latest': evidence,
            'ck1d_progress': (BUILD_RAW / 'ck1d/progress.txt').read_text() if (BUILD_RAW / 'ck1d/progress.txt').exists() else 'absent'}

if __name__ == '__main__':
    if sys.argv[1:2] == ['--runner']:
        sys.exit(measure.main())
    os.environ.setdefault('CC0_DEADLINE_UTC', '2026-11-02T20:37:15+00:00')
    tag = sys.argv[1]
    record = {'start': load()}
    try:
        rc = measure.main()
    finally:
        record['end'] = load()
        (measure.RAW / (tag + '-load.json')).write_text(json.dumps(record, indent=2)+'\n')
    sys.exit(rc)
