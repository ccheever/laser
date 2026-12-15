"""A broken range guard may trap, so test these mutants in separate builds."""
from pathlib import Path
import os, subprocess

group=Path(os.environ['GROUP'])
src=Path('content.lsrk').read_text()
cases=(group/'oracle/guards.lsrk').read_text()
prefix='pub fn test_gc_content_private_row_bounds'
cases+=prefix+(group/"oracle/limits.lsrk").read_text().split(prefix,1)[1].split("pub fn test_gc_content_private_",1)[0]
guards=['n>src.len or n>dst.len','read.first>bytes.len or read.count>bytes.len-read.first']
for i,guard in enumerate([None,*guards]):
    path=Path(f"bounds{i}.lsrk")
    if guard:
        assert src.count(guard)==1
    path.write_text((src.replace(guard,'false') if guard else src)+cases)
    p=subprocess.run([os.environ['LASER'],'test',path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    path.with_suffix('.log').write_text(p.stdout)
    print(p.stdout[-350:])
    if guard:
        assert p.returncode and ('FAIL' in p.stdout or 'trap' in p.stdout.lower() or 'abort' in p.stdout.lower()), p.stdout[-800:]
    else:
        assert not p.returncode and '2/2 passed' in p.stdout
Path('bounds.count').write_text(str(len(guards)))
