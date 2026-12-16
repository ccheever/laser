"""Diagnose the Wasm timeout with a bounded Pilot run of the same loop."""
from pathlib import Path
import json, tempfile, subprocess, os

def function(path,name):
    s=Path(path).read_text()
    return s[s.index('fn '+name+'('):].split('\n\n',1)[0]+'\n'

source=Path('vendor/base/text.lsrk').read_text()+'\n'
source+=function('vendor/piece_table/pool.lsrk','pt_span')
source+=function('changes.lsrk','lo_policy_trim')
source+='''
pub fn test_lo_policy_empty_header() -> bool:
    facets no_gc, fuel
    return lo_policy_trim(s: b"", both: true)==0
'''.replace('    ','\t')
with tempfile.TemporaryDirectory() as tmp:
    cmd=[os.environ['LASER'],'test','trim.lsrk','--json','--native-timeout-ms','2000','--pilot-fuel','200000']
    def check(s):
        Path(tmp,'trim.lsrk').write_text(s)
        p=subprocess.run(cmd,cwd=tmp,capture_output=True,text=True)
        print(p.returncode,p.stdout[-1200:],p.stderr[-400:],flush=True)
        return p.returncode,json.loads(p.stdout)
    code,clean=check(source)
    assert not code and clean['ok'] and clean['entry_errors']==0
    assert len(clean['entries'])==1 and clean['entries'][0]['status']=='complete'
    i=source.index('fn lo_policy_trim(')
    code,bad=check(source[:i]+source[i:].replace('while i<s.len:', 'while i<=s.len:',1))
    assert code and bad['fuel_exhausted']==1
    result=dict(command='laser '+' '.join(cmd[1:]),healthy=clean['passed'],
                mutant_fuel_exhausted=bad['fuel_exhausted'],status=bad['entries'][0]['status'])
    Path('oracle/review-loop.json').write_text(json.dumps(result,indent=2)+'\n')
