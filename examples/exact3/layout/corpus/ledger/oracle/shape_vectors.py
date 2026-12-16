"""One shape vector renderer for the sweep and the full replay."""
from vectors import raw, words

def shape_calls(args):
    calls=[]
    nodes,p,x,node,edge,a,b,*answers=args
    assert len(nodes)<=1024 and len(p)<=2048 and len(x)<=1024
    for mode,answer in enumerate(answers):
        assert len(answer.encode())<=8192
        calls.append(f'lcl_test_shape(nodes: {words(nodes)}, props: {words(p)}, extra: {words(x)}, node: {node}, edge: {raw(edge)}, both: {str(None not in [a,b]).lower()}, a: as_i32({(a or 0)%2**32}), b: as_i32({(b or 0)%2**32}), mode: {mode}, expected: {raw(answer)})')
    return calls
