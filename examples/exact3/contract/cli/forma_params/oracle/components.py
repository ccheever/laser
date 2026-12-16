from extra import Packet

def tests(oracle,literal):
    body="""
@export_abi
pub fn test_cli_fp_components() -> bool:
	var dst: FixedArray[u32,8]=fixed_new()
	var shorts: FixedArray[u32,8]=fixed_new()
"""
    for names,extra,expected,short in [
        ([],[],[],[]),
        (['A'],['A'],[0],[0]),
        (['f#A','g#A','f#A','f#B','C','f#B'],['X#C','f#A','f#B'],[0,1,0,2,3,2],[-1,-1,-1,2,-1,2]),
        (['z##Y','Z','z##Y'],[],[0,1,0],[3,0,3])]:
        p=Packet(3)
        items=[p.row(0,0,0,p.string(name)) for name in names]
        b=p.finish(0,p.ids(items),p.strings(extra))
        n=len(names)
        body+=f'\tif cli_components(b: {literal(b)},edit groups: dst.as_mut_slice().take_mut({n}),edit shorts: shorts.as_mut_slice().take_mut({n}))!={len(set(names))}: return false\n'
        for i,(x,y) in enumerate(zip(expected,short)):
            body+=f'\tif dst[{i}]!={x} or shorts[{i}]!={y if y>=0 else "CLI_FP_NONE"}: return false\n'
        if n:
            for x,y in [(n,n-1),(n-1,n)]:
                body+=f'\tif cli_components(b: {literal(b)},edit groups: dst.as_mut_slice().take_mut({x}),edit shorts: shorts.as_mut_slice().take_mut({y}))!=-1: return false\n'
    body+="""
	return true

@export_abi
pub fn test_cli_fp_pinning() -> bool:
	var dst: FixedArray[u32,8]=fixed_new()
"""
    for default,branches,expected in [
        ('a',[],[]),('a b',['p'],[]),('a b icon',['x'],[2]),
        ('a b a icon',['a','b','a'],[1,2,0]),('a b',['p','a'],[1]),
        ('a/#b,c a', ['x','b','none'],[3,0,1]),('a b',['a b'],[]),
        ('a b c',['cyc'],[0,1]),('a b c',['icon'],[3]),
        (' a b.c (b)', ['b','a'],[0,1]),('b',['z'],[1]),
        ('a',['unknown'],[0]),('x a',['a'],[4]),('c',['p'],[3]),
        ('b',['icon'],[]),('x',['z'],[4]),('a',['a.b'],[0])]:
        p=Packet(3)
        def pairs(rows):return p.ids([p.row(p.string(a),p.string(v)) for a,v in rows])
        names=[('a',[]),('b',[]),('icon',[]),('c',[]),('x',['b','a','bad']),('p',[]),('cyc',['cyc','c']),('z',[]),('z',['b'])]
        pool=p.ids([p.row(p.string(k),p.strings(v)) for k,v in names])
        icons=pairs([('icon','p'),('icon','c'),('p','b')])
        params=pairs([('p','mix(a, icon)'),('p','c'),('cyc','c')])
        value=p.string(default)
        rows=p.strings(branches)
        b=p.finish(pool,icons,params)
        call=f'cli_fp_pinned(b: {literal(b)},value: {value},branches: {rows},edit dst: dst.as_mut_slice()'
        body+=f'\tif {call}.take_mut({len(expected)}))!={len(expected)}: return false\n'
        for i,x in enumerate(expected):body+=f'\tif dst[{i}]!={x}: return false\n'
        if expected:body+=f'\tif {call}.take_mut({len(expected)-1}))!=-1: return false\n'
    # One u32 fits, the extra alias of p must refuse.
    body+=f"""
	return true

@export_abi
pub fn test_cli_fp_queue_limit() -> bool:
	facets fuel
	let b={literal(b)}
	var small: Arena[u32]=arena_new(4)
	if not small.push(5): return false
	if cli_fp_scan(b:,id: {value},edit seen: small): return false
	return not cli_fp_expand(b:,edit seen: small)
"""
    return body
