"""Reproduce both external audits' edits in separate temporary K joins."""
from pathlib import Path
import mutate
import json

# Original statement number and replacement within that statement.
edits = [
    (12, 'end<prev', 'end<=prev'),
    (24, 'span.count==name.len and ', ''),
    (45, 'a: name, b: slots.tail(other.first).take(other.count)',
         'a: slots.tail(other.first).take(other.count), b: name'),
    (91, ' or op==53', ''),
    (94, ' or op==52', ''),
    (163, '0..<', '1..<'),
    (194, 'index!=0', 'index>1'),
    (9, '0x200000000', '0x200000001'),
    (113, '0..<', '1..<'),
    (91, 'op<=60', 'op<=59'),
    (148, 'as_u64(values)', 'as_u64(count)'),
    (87, 'ix>=n', 'ix>n'),
    (91, 'op==53', 'op==53 or op==54'),
    (161, 'count:,', 'count: count-1,'),
]

second = [
    (14,'prev!=data.len','prev>data.len'),
    (12,' or not plan_utf8(data:, offset: prev, len: end-prev)',''),
    (89,'seen[ix]=1','seen[ix]=0'),
    (93,'resource: true','resource: false'),
    (91,'op==50','op==49'),
    (163,'unsettled[i]=1','unsettled[i]=0'),
    (186,'lowered[id]>1','lowered[id]>2'),
    (202,'id==PLAN_CODE_BAD_ROW or ',''),
    (19,')-first',')-%first'),
    (43,'(hi-lo)/2','(hi-lo+1)/2'),
    (7,'head<4','head<8'),
    (112,'indices.len<size','indices.len<=size'),
    (53,'pos>lo','pos>lo+1'),
    (126,'n!=rows.len/5','n>rows.len/5'),
]
# Keep the two confirmed equivalent cases even if the new smaller
# random samples do not happen to contain them.
equivalent = [(47,'order<0','order<=0'), (46,'region: false','region: true')]


def check():
    source=mutate.program()
    assert mutate.verify(source), 'unchanged audit replay failed'
    refused=[]
    survivors=[]
    fast={}
    for prefix,changes in [('M',edits),('A',second),('E',equivalent)]:
        for i,(line,old,new) in enumerate(changes,1):
            name=f'{prefix}{i:02}'
            path=Path('schedule.lsrk' if name in ('M08','E02') else 'observed.lsrk')
            if path not in fast:
                fast[path]=mutate.focus(source,path)
                assert mutate.verify(fast[path]),path
            body=path.read_text()
            lines=body.splitlines(True)
            row=lines[line-1]
            assert row.count(old)==1,(name,row)
            lines[line-1]=row.replace(old,new)
            def passed(program):
                assert program.count(body)==1,(name,row)
                return mutate.verify(program.replace(body,''.join(lines)))
            if passed(fast[path]) and passed(source):
                assert name in ('A09','E01','E02'),f'{name} survived'
                survivors.append(name)
            else:
                assert name not in ('A09','E01','E02'),name
                refused.append(name)
    print(json.dumps(dict(refused=refused,equivalent=survivors)))

if __name__=='__main__': check()
