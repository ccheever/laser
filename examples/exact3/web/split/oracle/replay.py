import struct, json, re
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
    # One set of constants per compiled plan. Cases still run independently.
    names=['nodes','regions','arms','strs','text','data','routes','derives']
    ids={}
    for j,(app,plan) in enumerate(data['plans'].items()):
        ids[app]=j
        for name,xs in zip(names,plan):
            raw=bytes(xs) if name in ('text','data') else struct.pack('<'+'I'*len(xs),*xs)
            yield f'\nconst WEB_SPLIT_FIXTURE_{j}_{name.upper()}: Slice[u8]={literal(raw)}\n'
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
        if kind=='initializer':
            params=inputs('rows',[case[2]])
            lines.append(f'return web_split_inert(store: {literal(case[1])}, {params})=={case[3]}')
        elif kind=='route_rows':
            _,store,routes,matches,expected=case
            params=inputs('routes matches',[routes,matches])
            n=len(expected)
            lines.append(f'var dst: FixedArray[u32,{n}]=fixed_new()')
            call=f'web_split_route_rows(store: {literal(store)}, {params}, edit docs: BUF)'
            lines.append('if '+call.replace('BUF',f'dst.as_mut_slice().take_mut({n-1})')+'!=-1: return false')
            lines.append('if '+call.replace('BUF','dst.as_mut_slice()')+f'!={n//3}: return false')
            lines.append('return '+' and '.join(f'dst[{j}]=={v}' for j,v in enumerate(expected)))
        elif kind=='chain':
            _,parents,flags,route,expected=case
            params=inputs('parents',[parents])
            n=len(expected)
            lines.append(f'var dst: FixedArray[u32,{n}]=fixed_new()')
            call=f'web_split_chain({params}, fallback: {literal(bytes(flags))}, route: {route}, edit dst: BUF)'
            lines.append('if '+call.replace('BUF',f'dst.as_mut_slice().take_mut({n-1})')+'!=-1: return false')
            lines.append('if '+call.replace('BUF','dst.as_mut_slice()')+f'!={n}: return false')
            lines.append('return '+' and '.join(f'dst[{j}]=={v}' for j,v in enumerate(expected)))
        elif kind=='admitted':
            _,rows,written,eligible,force,answer=case
            params=inputs('docs',[rows])
            lines.append(f'return web_split_admitted({params}, written: {written}, eligible: {eligible}, count_docs: {force})=={answer}')
        elif kind=='tab':
            _,tab,panel,text=case
            call=f'web_split_tab(tab: {literal(tab)}, panel: {panel}, edit dst: BUF)'
        elif kind=='selector':
            _,app,index,_,expected=case
            args=[]
            plan=data['plans'][app]
            for name,xs in zip(names,plan):
                key=f'WEB_SPLIT_FIXTURE_{ids[app]}_{name.upper()}'
                if name in ('text','data'): args.append(f'{name}: {key}')
                elif not xs: args.append(f'{name}: empty.as_slice().take(0)')
                else:
                    lines.append(f'var {name}: FixedArray[u32,{len(xs)}]=fixed_new()')
                    lines.append(f'if not web_split_words(raw: {key}, edit words: {name}.as_mut_slice()): return false')
                    args.append(f'{name}: {name}.as_slice()')
            router,each,seeds=plan[-1]
            params=', '.join(args)
            lines.append(f'return web_split_route_test({params}, region: {index}, router: {router}, each: {each}, seeds: {seeds})=={expected}')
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
                if j and s.endswith('regionLibrary){}'): boundaries+=f' and ends[{2*j}]==0'
            call=f'web_regions_data_library(store: {literal(case[1])}, {params}, edit state: state.as_mut_slice(), edit dst: BUF, edit ends: ends.as_mut_slice())'
        elif kind=='styles':
            _,fields,headers,source,text=case
            store=b''
            rows=[]
            for value in fields:
                rows.extend([len(store),len(value.encode())])
                store+=value.encode()
            params=inputs('rows',[rows])
            call=f'web_split_styles(store: {literal(store)}, {params}, headers: {headers}, module: {literal(source)}, edit dst: BUF)'
        elif kind=='census':
            _,templates,patterns,docs,text=case
            store=b''
            rows=[]
            for pair in templates+patterns+docs:
                for value in pair:
                    rows.extend([len(store),len(value.encode())])
                    store+=value.encode()
            params=inputs('rows',[rows])
            lines.append(f'var order: FixedArray[u32,{max(1,len(rows)//4)}]=fixed_new()')
            call=f'web_split_census(store: {literal(store)}, runtime: b"r.js", {params}, templates: {len(templates)}, patterns: {len(patterns)}, edit order: order.as_mut_slice(), edit dst: BUF)'
        elif kind=='arms':
            params=inputs('names mods stmts decl refs symbols dispatch selectors routes',case[2:11])
            lines.append(f'var state: FixedArray[u32,{len(case[2])*2}]=fixed_new()')
            lines.append(f'var graph: FixedArray[u32,{len(case[4])//7*5}]=fixed_new()')
            lines.append('var ends: FixedArray[u32,2]=fixed_new()')
            text=''.join(case[-1])
            if text: boundaries=f'ends[0]=={len(case[-1][0].encode())} and ends[1]=={len((case[-1][0]+case[-1][1]).encode())}'
            call=f'web_split_arms(store: {literal(case[1])}, {params}, edit mark: state.as_mut_slice(), edit graph: graph.as_mut_slice(), edit dst: BUF, edit ends: ends.as_mut_slice())'
        elif kind in ('boot','publish'):
            store=b''
            rows=[]
            for pair in case[1]:
                for value in pair:
                    rows.extend([len(store),len(value.encode())])
                    store+=value.encode()
            params=inputs('rows',[rows])
            runtime=case[2] if kind=="boot" and len(case)==4 else "regions/r.js"
            call=f'web_split_boot(runtime: {literal(runtime)}, store: {literal(store)}, {params}, edit dst: BUF)'
            text=case[-1]
            if kind=='publish':
                _,modules,lib,omit,paths,text,markup,digest,armed=case
                n=len(modules)+1
                for key,ty,size in [('paths','u8',len(paths)),('info','u32',n),('order','u32',n),
                                   ('pairs','u32',4*n),('runtime','u8',len(text.encode())),
                                   ('markup','u8',len(markup)),('digest','u8',44)]:
                    lines.append(f'var {key}: FixedArray[{ty},{size}]=fixed_new()')
                args=', '.join('edit '+k+': '+k+'.as_mut_slice()' for k in 'paths info order pairs runtime markup digest'.split())
                call=f'web_regions_data_split(store: {literal(store)}, {params}, library: {literal(lib or "")}, present: {int(lib is not None)}, omit: {int(omit)}, {args})'
                lines.append(f'if {call}!={len(text.encode())}: return false')
                for key,value in [('paths',paths),('runtime',text),('markup',markup),('digest',digest)]:
                    lines.append(f'if not {key}.as_slice().eq_at(0,{literal(value)}): return false')
                lines.append('return '+' and '.join(f'info[{j}]=={int(x)}' for j,x in enumerate([len(markup)]+armed)))
        if kind not in ('selector','publish','initializer','chain','admitted','route_rows'):
            n=len(text.encode())
            lines.append(f'var dst: FixedArray[u8,{max(1,n)}]=fixed_new()')
            if n:
                lines.append('if '+call.replace('BUF',f'dst.as_mut_slice().take_mut({n-1})')+'!=-1: return false')
            lines.append('if '+call.replace('BUF','dst.as_mut_slice()')+f'!={n}: return false')
            check=f'dst.as_slice().eq_at(0,{literal(text)})'
            if kind in ('arms','library') and text: check+=' and '+boundaries
            lines.append('return '+check)
        yield '\n\t'.join(lines)+'\n'

    for i,row in enumerate(Path('oracle/files.tsv').read_text().splitlines()):
        raw,pool,edits,assets,expected,size,read=row.split('\t')
        lines=[f'\npub fn test_web_split_files_{i}() -> bool:', 'facets fuel',
               'var empty: FixedArray[u32,1]=fixed_new()']
        if i==0:
            length=int(size)
            request=inputs('requests',[[0,6,1,length-1,6,7,length-1,length]])
            want=bytes.fromhex(read)
            lines.append(f'var src: FixedArray[u8,{len(want)}]=fixed_new()')
            query=f'web_split_activations(flat: {literal(bytes.fromhex(raw))}, names: {literal("a.htmlβ.html")}, {request}, edit dst: BUF)'
            lines.append('if '+query.replace('BUF',f'src.as_mut_slice().take_mut({len(want)-1})')+'!=-1: return false')
            lines.append('if '+query.replace('BUF','src.as_mut_slice()')+f'!={len(want)}: return false')
            lines.append(f'if not src.as_slice().eq_at(0,{literal(want)}): return false')
        args=inputs('edits assets',[[int(x) for x in a.split(',') if x] for a in [edits,assets]])
        text=bytes.fromhex(expected)
        n=len(text)
        lines.append(f'var dst: FixedArray[u8,{n}]=fixed_new()')
        call=f'web_split_files(flat: {literal(bytes.fromhex(raw))}, store: {literal(bytes.fromhex(pool))}, {args}, edit dst: BUF)'
        lines.append('if '+call.replace('BUF',f'dst.as_mut_slice().take_mut({n-1})')+'!=-1: return false')
        lines.append('if '+call.replace('BUF','dst.as_mut_slice()')+f'!={n}: return false')
        lines.append(f'return dst.as_slice().eq_at(0,{literal(text)})')
        yield '\n\t'.join(lines)+'\n'

def normalize(selectors,examples):
    tables={}
    cases=[]
    for kind,app,i,args,expected in selectors:
        if app not in tables: tables[app]=args
        assert args==tables[app]
        cases.append([kind,app,i,[],expected])
    return dict(plans=tables,cases=cases+examples)

def tests(file=None):
    tests='\n'.join(p.read_text() for p in sorted(Path('oracle').glob('*.lsrk')))
    tests+=''.join(cases())
    for i,row in enumerate(Path('oracle/runtime.tsv').read_text().splitlines()):
        present,library,expected=row.split('\t')
        n=len(expected.encode())
        tests+=f"""
pub fn test_web_split_runtime_{i}() -> bool:
	facets no_gc, fuel
	var buf: FixedArray[u8,{n}]=fixed_new()
	let lib={literal(library)}
	if web_split_runtime(library: lib, present: {present}, edit dst: buf.as_mut_slice().take_mut({n-1}))!=-1: return false
	if web_split_runtime(library: lib, present: {present}, edit dst: buf.as_mut_slice())!={n}: return false
	return buf.as_slice().eq_at(0,{literal(expected)})
"""
    if not file: return tests
    # The fast arm replays the exact functions in the full suite. Boot
    # calls the private JS quote helper in arms through documents.
    names=set(re.findall(r'^(?:pub )?fn (web_\w+)',file.read_text(),re.M))
    if file.stem=='arms': names.add('web_split_boot')
    blocks=re.findall(r'^pub fn test_.*?(?=^\S|\Z)',tests,re.M|re.S)
    selected=[b for b in blocks if names.intersection(re.findall(r'\b(web_\w+)\(',b))]
    assert selected,file
    prefix=tests[tests.index('fn web_split_words'):].split('pub fn test_')[0]
    if file.stem!='selector': prefix=prefix.split('const WEB_SPLIT_FIXTURE_')[0]
    return prefix+'\n'.join(selected)
