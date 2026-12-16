"""Replay the catalogue state machine against the stock compact provider."""
import os, re, sys, json, subprocess
from pathlib import Path
src='\n'.join(Path(f).read_text() for f in Path("oracle/modules").read_text().split())
src=re.sub(r'^from .*\n','',src,flags=re.M)
window=Path('oracle/boundaries.lsrk').read_text().split('\n',1)[0]
cases=Path('oracle/catalogue_cases.lsrk').read_text()
program='\n'.join([src,Path('catalogue.lsrk').read_text(),window,cases])
p=Path(os.environ.get("KMUTATE_ROOT") or os.environ["TMPDIR"])/'jc_catalogue.lsrk'
p.write_text(program)
if sys.argv[1:]==["fast"]:
    r=subprocess.check_output([os.environ['LASER'],'run',p,'--entry','jc_quick'],text=True)
    assert r.strip()=='1',r
else:
    r=json.loads(subprocess.check_output([os.environ['LASER'],'test',p,'--json']))
    assert r['ok'] and not r['entry_errors'] and r['passed']==cases.count('pub fn test_')
    assert len(r['entries'])==1 and r['entries'][0]['status']=='complete'
