"""Reproduce the external audit's 14 edits in separate temporary K joins."""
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

def check():
    source=mutate.program()
    assert mutate.verify(source), 'unchanged audit replay failed'
    refused=[]
    for i,(line,old,new) in enumerate(edits,1):
        name=f'M{i:02}'
        path=Path('schedule.lsrk' if i==8 else 'observed.lsrk')
        row=path.read_text().splitlines()[line-1]
        assert row.count(old)==1 and source.count(row+'\n')==1, (name,row)
        candidate=source.replace(row+'\n',row.replace(old,new)+'\n')
        assert not mutate.verify(candidate), f'{name} survived'
        refused.append(name)
    print(json.dumps(refused))

if __name__=='__main__': check()
