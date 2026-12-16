"""Check the compiler's report for exactly the tests in one input file."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

def test_file(path):
    path=Path(path)
    names=re.findall(r'^(?:pub )?fn (test_\w+)\(',path.read_text(),re.M)
    cmd=[os.environ['LASER'],'test',path,'--native-timeout-ms','3600000','--json']
    p=subprocess.run(cmd,capture_output=True,text=True)
    path.with_suffix('.log').write_text(p.stdout+p.stderr)
    if p.returncode:
        raise ValueError((path,p.returncode,p.stdout[-850:],p.stderr[-300:]))
    report=json.loads(p.stdout)
    row,=report['entries']
    if not (report['ok'] and report['test_report_version']==2 and report['entry_errors']==0
            and report['failed']==0 and report['passed']==len(names)>0
            and set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            and row['status']=='complete' and row['path']==str(path)
            and sorted(t['name'] for t in row['tests'] if t['status']=='passed')==sorted(names)
            and len(row['tests'])==len(names)):
        raise ValueError((path,p.stdout[-850:]))
    return len(names)

if __name__=='__main__':
    n=test_file(sys.argv[1])
    print(f'3-arm parity test {sys.argv[1]}: {n}/{n} passed (Native -O3 == ASan/UBSan == Pilot)')
