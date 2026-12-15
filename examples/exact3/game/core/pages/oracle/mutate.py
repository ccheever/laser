"""Require a failing runtime observation in the selected replay for each change."""
from pathlib import Path
import os, subprocess, sys
g=Path(sys.argv[1])
def read(name): return (g/name).read_text()
directory=''.join(read(name+'.lsrk') for name in ['pool','cursor','index'])
production=''.join(read('../vendor/game/data/'+f+'.lsrk') for f in ['text','digest'])
production+=''.join(read(name) for name in read('join').splitlines())
cases=[
    ('direction','p[node+4+2*n], slot: 1','p[node+4+2*n], slot: 0','order'),
    ('schedule','if cmp!=3: path[36]','if cmp==1: path[36]','order'),
    ('live','live[index]!=4294967296+generation','live[index]==4294967296+generation','transactions'),
    ('retain','if keep[i]==0','if keep[i]!=0','transactions'),
    ('shared','if shared and a==b','if false and a==b','sharing'),
    ('validation','id:): return i','id:): return declared.len','validation'),
    ('split','p[right+2]=17','p[right+2]=16','index_0'),
    ('copy','result.copies=copies','result.copies=0','index_1'),
    ('remove','p[a+2]=p[a+2]-1','p[a+2]=p[a+2]','index_3'),
    ('range','if mode==4 and found','if mode>=3 and found','index_0'),
    ('reserve','if need>gc_pages_room(p)','if need>=gc_pages_room(p)','retry'),
    ('release','p[2]=p[2]+1','p[2]=p[2]+2','index_0'),
    ('poison','if active: s.poison=1','if active: s.poison=0','control'),
    ('allocation','if state.fault==3: return 2','if state.fault==3: return 8','control'),
    ('comparison','if now[i]!=was[i]: return true','if now[i]!=was[i]: return false','control'),
    ('gap','if state.offset>=4','if state.offset>=3','stream_policy'),
    ('backward','hint-start)','hint-start+1)','stream_policy'),
    ('hint','valid=item.kind==1 and item.key==key','valid=item.kind==1','map_2'),
    ('guard','p[page+7+2*(hint&31)]=as_u64(value)','p[page+7+2*(hint&31)]=0','map_6'),
    ('probe','if s.command==3: reply=item.key==key','if s.command==3: reply=false','map_1'),
    ('digest','final_rounds: 3)','final_rounds: 2)','map_0'),
    ('cache','if cached and p[node+3]!=0','if false and p[node+3]!=0','map_1'),
    ('delta','if va.slot==vb.slot and va.key==vb.key','if va.key==vb.key','map_2'),
    ('sort','return not previous or order==1','return not previous or order<=2','refusal'),
    ('truncated','if n>src.len-4','if n>src.len','refusal'),
    ('capacity','if count*%stride+4>','if count*%stride+4+1000>','map_0'),
]
vectors=Path('vectors.lsrk').read_text()
def select(s, root):
    return ''.join('pub fn test_gc_pages_'+part for part in s.split('pub fn test_gc_pages_')[1:] if part.startswith(root))
failures=[]
for name,old,new,test in cases:
    if test=='order': body=directory+read('oracle/order.lsrk')
    elif test=='validation': body=read('registration.lsrk')
    elif test.startswith('index') or test=='retry':
        body=directory+read('oracle/replay.lsrk')
    elif test.startswith('map'): body=production+read('oracle/map_replay.lsrk')
    else:
        body={'control':read('policy.lsrk'),'stream_policy':read('stream.lsrk').split('// Numeric game')[0]}.get(test,production)
        body+=select(read('oracle/edges.lsrk'),test)
    assert old in body,(name,old)
    file=Path('seed_'+name+'.lsrk')
    file.write_text(body.replace(old,new)+select(vectors,test))
    result=subprocess.run([os.environ['LASER'],'test',file],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    Path('seed_'+name+'.log').write_text(result.stdout)
    if not result.returncode or 'FAIL test_gc_pages_'+test not in result.stdout:
        failures.append(name)
        print('unexpected',name,result.stdout[-900:],flush=True)
    else:
        print('refused',name,flush=True)
assert not failures,failures
