"""kmutate copies the oracle directory. Read the production providers in place."""
import os
from pathlib import Path
import subprocess
import sys

plan = Path(os.environ['CP_REGION_PLAN'])
sys.path[:0] = [str(plan),str(plan/'oracle')]
import parity_report
import replay

stem, = sys.argv[1:]
tsv = Path(stem+'.tsv').read_text()
if stem=='nan':
    source = replay.nan(tsv,plan)
elif stem=='division':
    source = replay.division(tsv)
else:
    assert stem=='steps'
    source,_ = replay.steps(tsv)
path = 'case.lsrk'
Path(path).write_text(source)
result = subprocess.run(parity_report.command(os.environ['LASER'],path),text=True,stdout=subprocess.PIPE)
passed,total = parity_report.counts(result.stdout,result.returncode,Path.cwd(),path)
sys.exit(int(passed!=total))
