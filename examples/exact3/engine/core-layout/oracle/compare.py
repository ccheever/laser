"""NaN payloads may differ only at typed float outputs."""
def floating(op, out, i):
    if op == 7:
        return 10 <= i <= 28 and i % 2 == 0 and out[i-1] == 2
    j = i - int(op == 20)
    if op in (1, 20) and j >= 3 and j % 7 in (3, 6):
        tag = out[i-2]
        return tag == 4 or (tag in (3, 6) and out[i-1] == 1)
    return False


def compare(expected, actual):
    left, right = expected.splitlines(), actual.splitlines()
    assert len(left)==len(right), (len(left),len(right))
    for line,(a,b) in enumerate(zip(left,right),1):
        if a==b:
            continue
        x,y = (list(map(int,s.split())) for s in (a,b))
        op,n,m=x[:3]
        assert len(x)==len(y)==3+n+m and x[:3+n]==y[:3+n], (line,a,b)
        out=x[3+n:]
        for i,(v,w) in enumerate(zip(out,y[3+n:])):
            if v!=w:
                assert floating(op,out,i) and min(v&0x7fffffff,w&0x7fffffff)>0x7f800000,(line,i,a,b)
