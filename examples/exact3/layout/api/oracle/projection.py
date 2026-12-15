"""Repack stock observation inputs into graph storage and check the handoff."""
from pathlib import Path
import struct


def pair(a,b):
    return (a<<32)|b


def physical(v):
    # Only the two input projections enter the graph. Neither the
    # comparison answer nor any address is part of either projection.
    fields=[0x300000007,pair(v[0],17),99,pair(*v[1:3]),0,0,
            pair(*v[3:5]),pair(*v[5:7]),0,0,0,0,0,*v[7:9],
            *(pair(v[i],v[i+1]) for i in (9,11,13,15)),v[17],
            pair(*v[19:21]),*v[21:23],0,pair(v[23],2*v[18]+v[24]),v[25]]
    assert len(fields)==26
    cursor=26
    placements=[]
    while cursor<len(v):
        head=v[cursor:cursor+6]
        cursor+=6
        rect=[0xdeadbeef]*4
        if head[5]:
            rect=v[cursor:cursor+4]
            cursor+=4
        present=v[cursor]
        cursor+=1
        block=[0xdeadbeef]*6
        if present:
            block=v[cursor:cursor+6]
            cursor+=6
        placements.extend([*head,*rect,present,*block])
    assert cursor==len(v) and len(placements) in (0,17)
    fields[23]=len(placements)//17
    return fields+placements+[0]*(17-len(placements))+v+[0]*(43-len(v))


def projections():
    cases=[]
    for line in Path("observe/oracle/rows.txt").read_text().splitlines():
        row=list(map(int,line.split()))
        if row[0]!=2:
            continue
        mid=8+row[6]
        assert len(row)==mid+row[7]
        words=row[1:8]+physical(row[8:mid])+physical(row[mid:])
        cases.append(struct.pack("<179Q",*words))
    assert cases
    tests=[]
    for i in range(0,len(cases),16):
        data=b"".join(cases[i:i+16])
        literal="".join(f"\\x{b:02x}" for b in data)
        tests.append(f'fn test_la_graph_summary_{i}() -> u32:\n\tfacets fuel\n'
                     f'\treturn la_replay_summary(b"{literal}")\n')
    return len(cases),len(tests),"\n".join(tests)
