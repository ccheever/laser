"""Run every committed vector and guard against the K in the kmutate copy."""
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
from join import body, root
import check

lead = runpy.run_path(str(Path(os.environ['CL_LEAD'])/'oracle/join.py'))
source = lead['library']() + '\n' + body(standalone=True)
tests, _ = check.replay((root/'oracle/vectors.tsv').read_text())
names = re.findall(r'^pub fn (test_cl_\w+)\(', tests, re.M)
if not names:
    sys.exit('No K tests found')
entry = '\npub fn cl_params_trial() -> u32:\n  facets no_gc, fuel\n'
for i, name in enumerate(names, 1):
    entry += f'  if not {name}(): return {i}\n'
Path('trial.lsrk').write_text(source + tests + entry + '  return 0\n')
run = subprocess.run([check.laser,'run','trial.lsrk','--entry','cl_params_trial'],
                     text=True,stdout=subprocess.PIPE,check=True)
if run.stdout.strip() != '0':
    sys.exit('Failed K replay at ' + run.stdout.strip())
