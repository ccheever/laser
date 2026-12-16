"""Test the landed provider boundaries using the production K source join."""
import os, sys, json, subprocess
from pathlib import Path
group=Path(__file__).resolve().parents[1]
os.chdir(group)
sys.path.insert(0,str(group/'oracle'))
from siblings import join
work=Path(os.environ['TMPDIR'])/'providers'
work.mkdir(parents=True,exist_ok=True)
# The join needs routing's type imports, even without the Rust workspace.
import sources
source=join(sources.stage(work,{}))
with source.open('a') as f:
    for name in ('routes','requests'):
        f.write('\n'+Path('repro',name+'.lsrk').read_text().expandtabs(2))
proc=subprocess.run([os.environ['LASER'],'test',source,'--native-timeout-ms','3600000','--json'],text=True,stdout=subprocess.PIPE)
out=proc.stdout
result=json.loads(out)
print(out)
assert result['ok'] and result['passed']==source.read_text().count('pub fn test_web_')
entry,=result['entries']
assert proc.returncode==0 and entry['status']=='complete' and Path(entry['path']).resolve()==source.resolve()
