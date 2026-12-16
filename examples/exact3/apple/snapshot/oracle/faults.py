"""One selected stock sequence for each independent fault, compiled together."""
import re, json
import program, replay
from pathlib import Path

def check(work,laser,run,record):
    anchors=[
        ('if cache.len!=1 or count>children.len','if cache.len==1 or count>children.len',202),
        ('if (h.ready&1)==0: return -1','if (h.ready&1)!=0: return -1',203),
        ('h.ready=h.ready|1','h.ready=h.ready|2',203),
        ('value==19: return canvas','value==19: return true',209),
        ('value<=7: return true','value<=7: return false',211),
        ('rows[p+5]==0: return -1','rows[p+5]==0: return 0',203),
        ('if parent==0:', 'if parent!=0:',204),
        ('if order[i]==id:', 'if order[i]!=id:',204),
        ('if check!=0: return check','if check!=0: return 0',212),
        ('roles[2*i+1]==7','roles[2*i+1]==6',216),
        ('if tables[i]!=template:', 'if tables[i]==template:',211),
        ('and (rows[at+2]&8)!=0','and (rows[at+2]&8)==0',213),
        ('w=right-left','w=right+left',205),
        ('h=bottom-top','h=bottom+top',206),
        ('roles[i]==none: continue','roles[i]!=none: continue',236),
        ('required>capacity: return 0','required>=capacity: return 0',236),
        ('origin-0.25','origin+0.25',231),
        ('x-=f32_from_bits(offsets','x+=f32_from_bits(offsets',231)]
    before,after=program.source().split('// Default (core)',1)
    tests=replay.tests(Path('oracle/vectors.txt')).split('@export_abi\n')[1:]
    parts=[before]
    for i,(old,new,case) in enumerate(anchors):
        assert after.count(old)==1,old
        body='// Default (core)'+after.replace(old,new)+'\n'+tests[case]
        parts.append(body.replace('apple_',f'apple_seed{i}_').replace(f'apple_seed{i}_shared_','apple_shared_').replace(f'apple_seed{i}_snapshot_layout','apple_snapshot_layout'))
    (work/'faults.lsrk').write_text('\n'.join(parts))
    result=json.loads(run([laser,'test','faults.lsrk','--json'],negative=True))
    assert result['failed']==len(anchors) and not result['passed'],result
    record['faults']={'variants':anchors,'refused':result['failed']}
