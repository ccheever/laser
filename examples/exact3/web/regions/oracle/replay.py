import json,struct
from pathlib import Path

def b(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in s.encode())+'"'

def boolean(v):
    return str(v).lower()

def strings(name,call,want):
    return f'''pub fn test_web_regions_{name}() -> bool:
	var dst: FixedArray[u8,{max(1,len(want.encode()))}]=fixed_new()
	var info: FixedArray[u32,1]=fixed_new()
	let n={call.replace("DST","edit dst: dst.as_mut_slice()")}
	return n=={len(want.encode())} and dst.as_slice().eq_at(0,{b(want)})
'''

def flatten_values(rows):
    store=bytearray()
    ops=[]
    def visit(v):
        if v is None:
            ops.extend([0,0,0])
        elif isinstance(v,bool):
            ops.extend([1+int(v),0,0])
        elif isinstance(v,str):
            raw=v.encode()
            ops.extend([3,len(store),len(raw)])
            store.extend(raw)
        elif isinstance(v,list):
            ops.extend([7,len(v),0])
            for element in v: visit(element)
        elif isinstance(v,dict):
            ops.extend([8,len(v),0])
            for key,item in v.items():
                visit(key)
                visit(item)
        else:
            tag=6 if isinstance(v,float) else 4 if v>=0 else 5
            bits=struct.unpack("<Q",struct.pack("<d",v))[0] if tag==6 else v%(1<<64)
            ops.extend([tag,bits&0xffffffff,bits>>32])
    for row in rows:
        assert len(row)==3
        for v in row: visit(v)
    return store.decode(),ops

def replay(rows):
    yield pending_budget()
    for i,row in enumerate(rows):
        kind,*args=row
        name=kind+str(i)
        if kind in ('template','boot'):
            press,flags,want=args
            if kind=='template':
                call=f'web_regions_loader_template(press: {boolean(press)}, flags: {flags}, compact: false, DST)'
            else:
                kernel=b('a"<-->\u2028')
                data=b("const rows=['π'];" if press else "const full=[];")
                call=f'web_regions_loader(kernel: {kernel}, manifest: {data}, hints: b"hint();", capture: b"capture();", press: {boolean(press)}, flags: {flags}, DST, edit detail: info.as_mut_slice())'
            yield strings(name,call,want)
        elif kind=="custom":
            template,flags,want=args
            yield strings(name,f'web_regions_alternatives(template: {b(template)}, flags: {flags}, DST)',want)
        elif kind=="diagnostic":
            code,want=args
            yield strings(name,f'web_regions_loader_error(detail: {code}, DST)',want)
        elif kind=="values":
            values,want=args
            store,ops=flatten_values(values)
            desc="ops.as_slice()" if ops else "ops.as_slice().take(0)"
            call=f'web_regions_quote_rows(store: {b(store)}, values: {desc}, DST)'
            yield strings(name,call,want).replace('\tvar dst:',array("ops",ops or [0])+'\tvar dst:')
        elif kind=="chunk":
            value,want=args
            yield strings(name,f'web_regions_chunk(source: {b(value)}, DST)',want)
        elif kind in ("map","stack"):
            store=""
            rows=[]
            if kind=="map":
                table,module,want,digest=args
                table=[(k,v) for k,v in table.items()]
            else:
                index,table,want=args
            for fields in table:
                for item in fields:
                    if isinstance(item,int):
                        rows.append(item)
                    else:
                        rows.extend([len(store.encode()),len(item.encode())])
                        store+=item
            prefix=array("rows",rows or [0])
            desc="rows.as_slice()" if rows else "rows.as_slice().take(0)"
            common=f'store: {b(store)}, rows: {desc}'
            if kind=="map":
                prefix+='\tvar hash: FixedArray[u8,44]=fixed_new()\n'
                call=f'web_regions_map({common}, module: {b(module or "")}, shared: {boolean(module is not None)}, DST, edit digest: hash.as_mut_slice())'
                test=strings(name,call,want).replace('return n==',f'return hash.as_slice().eq_at(0,{b(digest)}) and n==')
            else:
                call=f'web_regions_attach_stack({common}, index: {index}, visits: b"", dynamic: true, literal: false, DST)'
                test=strings(name,call,want)
            yield test.replace('\tvar dst:',prefix+'\tvar dst:')
        elif kind=='sri':
            path,*results=args
            for fn,want in zip(['sri','verified','declaration'],results):
                key="kernel" if fn=="declaration" else "path"
                yield strings(fn+str(i),f'web_regions_{fn}({key}: {b(path)}, DST)',want)
        elif kind=='share':
            sh,docs,routes,want=args
            yield f'pub fn test_web_regions_{name}() -> bool:\n\treturn web_regions_share_url(shells: {sh}, documents: {docs}, routes: {routes})=={boolean(want)}\n'
        elif kind=='overlap':
            path,file,want=args
            yield f'pub fn test_web_regions_{name}() -> bool:\n\treturn web_regions_overlap(path: {b(path)}, file: {b(file)})=={int(want)}\n'
        elif kind=="scalar":
            source,script=args
            # These are the input expressions supplied by lowering on the
            # two successful scalar fixtures. Compare the whole writer suffix.
            if "writeBoth" in source:
                slots=[(0,'""'),(1,'""')]
                bindings=[(3,'s1'),(2,'s0')]
                actions=[(1,'write(0,"A");write(1,"B");')]
            else:
                assert 'tags: string[2]' in source
                slots=[(0,'"a,b"'),(1,'"a,b,c"'),(2,'$max(["initial"],2,"tags")')]
                bindings=[(1,'(()=>{var $v10=$checkedJoin(s2,",",67108864);return $v10;})()')]
                actions=[(4,'var $v10=s1.split(",").map(p=>p.toWellFormed());write(2,$max($v10,2,"tags"));'),
                         (2,'var $v10=s0.split(",").map(p=>p.toWellFormed());write(2,$max($v10,2,"tags"));')]
            store=""
            arrays=""
            for key,group in [("slots",slots),("bindings",bindings),("actions",actions)]:
                words=[]
                for site,value in group:
                    words.extend([site,len(store),len(value)])
                    store+=value
                arrays+=array(key,words)
            call=f'web_regions_scalar(store: {b(store)}, urls: slots.as_slice().take(0), slots: slots.as_slice(), bindings: bindings.as_slice(), actions: actions.as_slice(), prelude: b"", href: b"", literal: true, staged: true, presses: false, DST)'
            yield strings(name,call,script[script.rindex("let coldAddress;"):]).replace('\tvar dst:',arrays+'\tvar dst:')
        elif kind=="cache":
            regions,keys,route,guards,site,*other=args
            if not regions: continue
            code=f"pub fn test_web_regions_{name}() -> bool:\n"
            spans=[]
            store=""
            tags=[]
            for j,(parent,arm,when,direct,indirect,quiet,unmatched) in enumerate(regions):
                word=direct or ""
                spans.extend([parent,arm,len(store.encode()),len(word.encode())])
                store+=word
                tag=(4 if quiet else 1) if direct is not None else (0 if indirect==None else 2+int(indirect))
                tags.append(tag)
                call=f'web_regions_guard_step(is_when: {boolean(when)}, direct: {int(direct!=None)}, indirect: {0 if indirect==None else 1+int(indirect)}, quiet: {boolean(quiet)})'
                code+=f'\tif {call}!={tag}: return false\n'
                code+=f'\tif web_regions_unmatched(sparse: {boolean(4294967295 in keys)}, explicit: {boolean(j in keys)}, indexed: web_regions_guard_test(tags: {raw_bytes(tags)}, id: {j}, request: 0))!={boolean(unmatched)}: return false\n'
            code+=array("rows",spans)+array("keys",keys or [0])
            code+=f'\tvar dst: FixedArray[u32,{len(regions)+1}]=fixed_new()\n'
            code+=f'\tlet tags={raw_bytes(tags)}\n'
            code+=f'\tlet g=web_regions_guards(kinds: tags, edit dst: dst.as_mut_slice())\n'
            code+=f'\tif g!={len(guards)}: return false\n'
            for j,x in enumerate(guards): code+=f'\tif dst[{j}]!={x}: return false\n'
            if keys:
                code+=f'\tlet n=web_regions_requests(tags:, store: {b(store)}, rows: rows.as_slice(), known: {boolean(route!=None)}, name: {b(route or "")}, edit dst: dst.as_mut_slice())\n'
                code+=f'\tif n!={len(keys)}: return false\n'
                for j,x in enumerate(keys): code+=f'\tif dst[{j}]!={x}: return false\n'
            code+=f'\tlet m=web_regions_site(tags:, store: {b(store)}, rows: rows.as_slice(), keys: keys.as_slice().take({len(keys)}), parent: 0, arm: 0, scan: false, edit dst: dst.as_mut_slice())\n'
            code+=f'\tif m!={-2 if site==None else len(site)}: return false\n'
            for j,x in enumerate(site or []): code+=f'\tif dst[{j}]!={x}: return false\n'
            yield code+'\treturn true\n'
        elif kind=="module":
            path,raw,loader,want=args
            yield strings(name,f'web_regions_module(url: b"prelude;", continuation: {b(path)}, integrity: {b(raw)}, loader: {b(loader or "")}, has_loader: {boolean(loader is not None)}, DST)',want)
        elif kind=="view":
            factory,want=args
            yield strings(name,f'web_regions_view(factory: {b(factory)}, DST)',want)
        elif kind=="continuation":
            flags,script,head,first,last,cover,want=args
            rows=[head+2,head+3,0,1,0,0,0,head,head+1,1,1,0,0,5,last,last,0,0,0,0,2]
            call=f'web_regions_continuation(script: {b(script)}, store: b"BA", rows: rows.as_slice(), first: {first}, last: {last}, view: b"const view=newView", live: b"live", url: b"url;", paths: b"{{}}", cover: {b(cover)}, flags: {flags}, DST, edit detail: info.as_mut_slice())'
            yield strings(name,call,want).replace('\tvar dst:',array("rows",rows)+'\tvar dst:')
        elif kind=="edit":
            text,needle,want=args
            yield f'pub fn test_web_regions_{name}() -> bool:\n\treturn web_regions_template(template: {b(text)}, source: {b(needle)})=={want}\n'
        elif kind=="eligible":
            router,slots,routes,a,d,s=args
            want=int(a)+int(d)*2+int(s)*4
            yield f'''pub fn test_web_regions_{name}() -> bool:
	return web_regions_read(router: {router}, slots: {raw_bytes(slots)}, routes: {raw_bytes(routes)}, resources: false, mutations: false, browser: false, windowed: false, addressed: false, synchronous: false, drag: false, pages: false)=={want}
'''
        elif kind=="rows":
            values,want=args
            store=""
            rows=[]
            for key,value,missing in values:
                for item in [key,value]:
                    rows.extend([len(store.encode()),len(item.encode())])
                    store+=item
                rows.append(int(missing))
            call=f'web_regions_rows(paths: b"{{}}", store: {b(store)}, rows: rows.as_slice(), DST)'
            yield strings(name,call,want).replace('\tvar dst:',array("rows",rows)+'\tvar dst:')
        elif kind in ("guard","direct"):
            router,ops,*rest=args
            if not ops: continue
            code=f"pub fn test_web_regions_{name}() -> bool:\n"+array("ops",ops)
            call=f'(router: {router}, ops: ops.as_slice())'
            if kind=="direct":
                code+=f'\treturn web_regions_direct{call}=={rest[0] if rest[0]!=None else -1}\n'
            else:
                short,writes,uses,needed=rest
                code+=f'\tif web_regions_name_guard{call}!={int(short) if short!=None else -1}: return false\n'
                code+=f'\treturn web_regions_router{call}=={int(writes)+int(uses)*2+int(needed)*4}\n'
            yield code

def raw_bytes(values):
    return 'b"'+''.join("\\x%02x"%x for x in values)+'"'

def array(name,values):
    return f"\tvar {name}: FixedArray[u32,{len(values)}]=fixed_new()\n"+''.join(f'\t{name}[{i}]={v}\n' for i,v in enumerate(values) if v)

def pending_budget():
    # Exercise the actual allocation refusal paths with space for zero
    # and one pending u32. The shipping arena has no preset limit.
    source=Path("graph.lsrk").read_text()
    start=source.index("fn web_regions_only_names(")
    body=source[start:source.index("\n\n",start) if "\n\n" in source[start:] else len(source)]
    assert body.count("pending: Arena[u32]=arena_new(0)")==1
    copies=[body.replace("web_regions_only_names",f"web_regions_pending_{size}")
                .replace("pending: Arena[u32]=arena_new(0)",f"pending: Arena[u32]=arena_new({size})")
            for size in (1,4)]
    return "\n".join(copies)+"""
pub fn test_web_regions_pending_budget() -> bool:
	var offsets: FixedArray[u32,3]=fixed_new()
	var ops: FixedArray[u32,3]=fixed_new()
	offsets[1]=3
	offsets[2]=3
	ops[0]=7
	if not web_regions_only_names(router: 0, offsets: offsets.as_slice(), ops: ops.as_slice()): return false
	if web_regions_pending_1(router: 0, offsets: offsets.as_slice(), ops: ops.as_slice()): return false
	if web_regions_pending_4(router: 0, offsets: offsets.as_slice(), ops: ops.as_slice()): return false
	ops[0]=1
	return web_regions_pending_4(router: 0, offsets: offsets.as_slice(), ops: ops.as_slice())
"""
