import struct, json
from pathlib import Path

def literal(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(c) if 32<=c<=126 and c not in (34,92) else '\\x%02x'%c for c in s)+'"'

def vectors():
    return json.loads(Path('oracle/vectors.json').read_text())

def cases():
    yield '''
fn web_split_words(raw: Slice[u8], edit words: Slice[u32]) -> bool:
	facets no_gc, fuel
	if raw.len/4!=words.len: return false
	for i in 0..<words.len: words[i]=raw.read_u32_le(i*4)
	return true
'''
    data=vectors()
    for i,case in enumerate(data['cases']):
        kind=case[0]
        lines=[f'\npub fn test_web_split_{kind}_{i}() -> bool:', 'facets no_gc, fuel']
        def array(key,xs):
            if not xs:
                return 'empty.as_slice().take(0)'
            raw=literal(struct.pack('<'+'I'*len(xs),*xs))
            lines.append(f'var {key}: FixedArray[u32,{len(xs)}]=fixed_new()')
            lines.append(f'if not web_split_words(raw: {raw}, edit words: {key}.as_mut_slice()): return false')
            return key+'.as_slice()'
        lines.append('var empty: FixedArray[u32,1]=fixed_new()')
        def inputs(keys,data):
            return ', '.join(k+': '+array(k,v) for k,v in zip(keys.split(),data))
        if kind=='selector':
            _,app,index,args,expected=case
            params=inputs('test routes nodes arms derives code',[args[0]]+data['plans'][app])
            params+=', '+', '.join(k+': '+str(v) for k,v in zip('router parent arm seeds'.split(),args[1]))
            lines.append(f'return web_split_route_test({params})=={expected}')
        elif kind=='library':
            params=inputs('names mods stmts decl refs symbols reserved',case[2:9])
            lines.append(f'var state: FixedArray[u32,{len(case[2])*2}]=fixed_new()')
            lines.append('var ends: FixedArray[u32,5]=fixed_new()')
            output=case[-1] or []
            text=''.join(output)
            for j,s in enumerate(output):
                end=len(''.join(output[:j+1]).encode())
                if j==0: boundaries=f'ends[0]=={end}'
                else: boundaries+=f' and ends[{2*j-1}]=={end}'
            call=f'web_regions_data_library(store: {literal(case[1])}, {params}, edit state: state.as_mut_slice(), edit dst: BUF, edit ends: ends.as_mut_slice())'
        elif kind=='arms':
            params=inputs('names mods stmts decl refs symbols dispatch selectors routes',case[2:11])
            lines.append(f'var state: FixedArray[u32,{len(case[2])*2}]=fixed_new()')
            lines.append(f'var graph: FixedArray[u32,{len(case[4])//7*5}]=fixed_new()')
            lines.append('var ends: FixedArray[u32,2]=fixed_new()')
            text=''.join(case[-1])
            if text: boundaries=f'ends[0]=={len(case[-1][0].encode())} and ends[1]=={len((case[-1][0]+case[-1][1]).encode())}'
            call=f'web_split_arms(store: {literal(case[1])}, {params}, edit mark: state.as_mut_slice(), edit graph: graph.as_mut_slice(), edit dst: BUF, edit ends: ends.as_mut_slice())'
        elif kind=='boot':
            store=b''
            rows=[]
            for pair in case[1]:
                for value in pair:
                    rows.extend([len(store),len(value.encode())])
                    store+=value.encode()
            params=inputs('rows',[rows])
            call=f'web_split_boot(runtime: b"regions/r.js", store: {literal(store)}, {params}, edit dst: BUF)'
            text=case[-1]
        if kind!='selector':
            n=len(text.encode())
            lines.append(f'var dst: FixedArray[u8,{max(1,n)}]=fixed_new()')
            if n:
                lines.append('if '+call.replace('BUF',f'dst.as_mut_slice().take_mut({n-1})')+'!=-1: return false')
            lines.append('if '+call.replace('BUF','dst.as_mut_slice()')+f'!={n}: return false')
            check=f'dst.as_slice().eq_at(0,{literal(text)})'
            if kind in ('arms','library') and text: check+=' and '+boundaries
            lines.append('return '+check)
        yield '\n\t'.join(lines)+'\n'

def normalize(selectors,examples):
    # Keep the shared plan once per fixture. Only code slices whose length
    # matches the three-op router projection can be inspected by K.
    tables={}
    cases=[]
    for kind,app,i,args,expected in selectors:
        test,routes,nodes,arms,derives,code,params=args
        compact=[]
        for rows,width in [(arms,5),(derives,3)]:
            for j in range(width-2,len(rows),width):
                start,n=rows[j:j+2]
                rows[j]=len(compact)
                if n==6: compact+=code[start:start+n]
        plan=[routes,nodes,arms,derives,compact]
        if app not in tables: tables[app]=plan
        assert plan==tables[app]
        cases.append([kind,app,i,[test,params],expected])
    return dict(plans=tables,cases=cases+examples)
