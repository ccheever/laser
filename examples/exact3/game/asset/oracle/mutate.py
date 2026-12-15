from pathlib import Path
import os, subprocess
d=Path(os.environ['S'])
src=(d/'suite.lsrk').read_text()
mutations=[
("model","if vertices==0","if vertices==3"),
("motion","joints>256 or clips>65535","joints>257 or clips>65535"),
("ranges","pairs[i*2+1]=spans[i+1]","pairs[i*2+1]=0"),
('wire','if b[4]!=kind: return 822','if b[4]!=kind: return 821'),
('lookup','cost[0]+=1','cost[0]+=2'),
('pcm','dd=dd+%','dd=dd-%'),
('pixel','v=v+%dst','v=v-%dst'),
('chain','if enc==2: return 8','if enc==2: return 4'),
]
for name,old,new in mutations:
    assert old in src,old
    path=d/(name+'.lsrk')
    path.write_text(src.replace(old,new,1))
    p=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (d/(name+'.log')).write_text(p.stdout)
    if p.returncode==0 or 'FAIL test_ga_' not in p.stdout:
        raise RuntimeError((name,p.stdout[:1200]))
    print('refused',name)
