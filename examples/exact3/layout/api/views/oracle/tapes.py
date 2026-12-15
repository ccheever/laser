import struct
from collections import Counter
from common import literal

def words(buf):
    return struct.unpack(f"<{len(buf)//4}I",buf)
def pack(seq):
    return struct.pack(f"<{len(seq)}I",*seq)

def projections(answers,replies):
    """Match the Rust map by key in request order. Keep paint order verbatim."""
    expected=words(answers)
    tape=words(replies)
    i=j=0
    cases=[]
    counts=Counter()
    while i<len(expected):
        kind,status,detail,n,m=expected[i:i+5]
        counts[kind,status]+=1
        rows=expected[i+5:i+5+n]
        calls=expected[i+5+n:i+5+n+m]
        i+=5+n+m
        size,cap=tape[j:j+2]
        j+=2
        end=j+size
        saved=[]
        keys=[]
        visits=[]
        while j<end:
            action,x,y,b1,b2,space,length=tape[j:j+7]
            response=tape[j+7:j+7+length]
            if action==4:visits.extend([x,y])
            if action==7:keys.append((x,y))
            if action==0:assert response[0]==kind
            saved.extend([action,length])
            if action:saved.extend([x,y])
            if action==7:saved.extend([b1,b2])
            if action==8:saved.append(space)
            saved.extend(response)
            j+=7+length
        assert j==end and tuple(visits)==calls
        if kind==1 and not status:
            table={rows[p:p+2]:rows[p:p+31] for p in range(0,n,31)}
            assert len(keys)==len(table)==n//31 and set(keys)==set(table)
            rows=[v for key in keys for v in table[key]]
        width=31 if kind else 11
        assert n%width==0
        data=pack([kind,status,detail,n//width,len(saved),*saved,*rows])
        cases.append((cap,data))
    assert i==len(expected) and j==len(tape)
    print("projection cases",len(cases),counts)
    return cases,{f"{k}/{s}":v for (k,s),v in counts.items()}

def projection_tests(cases):
    return "".join(f"""
fn test_la_projection_{i}() -> u32:
	facets fuel
	var a: FixedArray[u32, {cap}]=fixed_new()
	return la_views_projection_test(data: b"{literal(data)}", edit a: a.as_mut_slice())
""" for i,(cap,data) in enumerate(cases))
