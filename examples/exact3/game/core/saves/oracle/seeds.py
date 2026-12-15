"""One compilation, independently observable wrong decisions."""
from pathlib import Path
import re
import sys
import subprocess

text=Path('replay.lsrk').read_text()
seeds=[
    ('head','v<3 or v>5','v<4 or v>5'),
    ('case','storage==0 or storage==2','storage==0 or storage==3'),
    ('case','not scan and previous>id','not scan and previous<id'),
    ('case','storage==1 and n!=0','storage==1 and n==0'),
    ('case','if status!=0: return gc_saves_bad(p:, code: 10','if status==0: return gc_saves_bad(p:, code: 10'),
    ('route','if invalid or paths.len%2!=0','if not invalid or paths.len%2!=0'),
    ('refusal','held save identity ','bad save identity '),
    ('outcome','if counters[i]!=0','if counters[i]==0'),
]
for _,before,after in seeds:
    assert text.count(before)==1, before
    text=text.replace(before,after)
Path('mutant.lsrk').write_text(text)
proc=subprocess.run([sys.argv[1],'test','mutant.lsrk'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
Path('mutant.log').write_text(proc.stdout)
assert proc.returncode!=0
for group,_,_ in seeds:
    assert 'test_gc_saves_'+group in proc.stdout, (group, proc.stdout[-512:])
print(len(seeds))
