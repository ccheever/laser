#!/usr/bin/env python3
"""[observed] Sequential independent checks; a failure never supplies a result."""
from pathlib import Path
import sys
from run import run, RAW

names = sys.argv[1:] or (RAW/'probe-names.txt').read_text().split()
for name in names:
    try:
        run('probe-'+name, ['lake', 'env', 'lean', '--run', 'Diag1k/Measure.lean',
                           'Diag1k.Probes', 'prop', 'Diag1k.Probes.'+name])
    except SystemExit as ex:
        if str(ex) == 'lane deadline':
            raise
        print('FAILED', name, ex, flush=True)
