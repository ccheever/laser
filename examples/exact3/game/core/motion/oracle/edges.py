"""Require a failing runtime assertion for each edit of the keeper."""
from pathlib import Path
import os,subprocess
here=Path(os.environ['here'])
src=''.join((here/f).read_text() for f in ('index.lsrk','deadlines.lsrk'))
edges=(here/'oracle/edges.lsrk').read_text()+(here/'oracle/keeper-audit.lsrk').read_text()
edits=[
    ('alignment','n<16 or n%16!=0 or n>dst.len','n<16 or n>dst.len'),
    ('saturating','s[5]==1 and end>0','s[5]==1 and end>1'),
    ('fits','words<=4294967295','words<4294967295'),
    ('cursor','as_u64(row)+16>s[0]','as_u64(row)+16>=s[0]'),
    ('reread','serial!=s[3] or s[5]==3','serial!=s[3] or s[5]==9'),
    ('replay','let _=gc_motion_apply(edit s:,batch: prior)','let _=true'),
    ('empty','s[5]==4 and batch[1]>0','s[5]==4'),
    ('storage','if s[5]!=5 and gc_motion_contract','if true and gc_motion_contract'),
    ('order','return gc_motion_less(a: b[y+3], b: a[x+3])','return gc_motion_less(a: a[x+3], b: b[y+3])'),
    ('prefix','a[x+4]!=b[y+4]','false'),
    ('key','if a[left+j]!=b[right+j]','if false'),
    ('look','a: a[x+2], b: b[y+2]','a: b[y+2], b: a[x+2]'),
    ('output','fields[2]=s[row+1]&4294967295','fields[2]=0'),
    ('unpack','dst[i]=as_u8(s[p+8+(i%64)/8]>>shift)','dst[i]=0'),
    ('reset','dst[14]=0','dst[14]=s[14]'),
    ('detach','n>dst.len','n>=dst.len'),
    ('read','s[4]=s[4]+batch[1]','s[4]=s[4]+1'),
    ('set','s[4]=s[4]+1','s[4]=s[4]+2'),
    ('copy','s[4]+(s[1]<<1)','s[4]+s[1]'),
    ('stale','s[3]!=serial','false'),
    ('capacity','capacity>16','capacity>=16'),
    ('quarter','capacity>(used<<2)','capacity>=(used<<2)'),
    ('trim','s[14]=0\n\ts[3]=serial','s[14]=4\n\ts[3]=serial'),
    ('reserve','if gc_motion_need(s:,batch:,prior:)>as_u64(s.len)','if gc_motion_need(s:,batch:,prior:)>=as_u64(s.len)'),
    ('seal','batch[4]!=1','batch[4]==1'),
    ('retry','batch[4]=2','batch[4]=1'),
    ('restart','serial!=s[3] or','false or'),
    ('full','return need\n\tlet row','return 1\n\tlet row'),
    ('early','end=end-1','end=end-0'),
    ('removal','s[5]==2 and not has','false and not has'),
    ('ignored','if fault==8','if fault==9'),
    ('pause','if paused and fault!=7','if paused'),
    ('untracked','keep.selector!=GC_KEEP_DEADLINES','false'),
    ('running','s[row+3]>=tick-1','s[row+3]>tick-1'),
    ('overlay','latest>=tick-1','latest>tick-1'),
    ('latest','end>latest','end<latest'),
    ('delivery','if gc_motion_find(s:,batch:,row:)==0','if false'),
]
laser=os.environ['LASER']
subprocess.run(["node",str(here/"oracle/expand.mjs"),"--replay"],check=True)
subprocess.run([laser,"test","shader.lsrk"],check=True)
subprocess.run(['python3',str(here/'oracle/projections.py')],check=True)
subprocess.run(['node',str(here/'oracle/wakes.mjs')],check=True)
Path('edges.lsrk').write_text(src+edges)
subprocess.run([laser,'test','edges.lsrk'],check=True)
invalid=[]
for name,old,new in edits:
    assert src.count(old)==1,old
    path=Path(f'edge_{name}.lsrk')
    path.write_text(src.replace(old,new)+edges)
    run=subprocess.run([laser,'test',str(path)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    path.with_suffix('.log').write_text(run.stdout)
    if run.returncode==0 or 'FAIL test_gc_' not in run.stdout:
        print(name,run.stdout[:300],flush=True)
        invalid.append(name)
assert not invalid,invalid
print('rejected',len(edits),'keeper mutations')
