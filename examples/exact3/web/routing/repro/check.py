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
out=subprocess.run([os.environ['LASER'],'test',source,'--json'],text=True,stdout=subprocess.PIPE).stdout
result=json.loads(out)
print(out)
assert result['ok'] and result['passed']==source.read_text().count('pub fn test_web_')
