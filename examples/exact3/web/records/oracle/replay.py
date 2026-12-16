from pathlib import Path
import json

def compact(obj):
    return json.dumps(obj,ensure_ascii=False,separators=(',',':'))

def bool_literal(v):
    return str(v).lower()

def literal(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in data)+'"'

def tests(rows):
    parts = [table_cases(rows),limited_reader(),typed_receipt(rows),invalid_fields(rows),Path('oracle/replay.lsrk').read_text(),stage_bounds(),selection_bounds(),record_bounds()]
    parts.extend(src.read_text() for src in sorted(Path('repro').glob('*.lsrk')))
    for i, (tag,*args) in enumerate(rows):
        lines = ['@export_abi', f'pub fn test_web_records_{tag}_{i}() -> bool:', '\tfacets no_gc, fuel']
        def check(condition):
            lines.append(f'\tif {condition}: return false')
        def compare(call,expected):
            n = len(expected.encode())
            check(call+'!='+str(n))
            check(f'not buf.as_slice().eq_at(0,{literal(expected)})')
        dst = 'edit dst: buf.as_mut_slice())'
        if tag!='lines':
            lines.append('\tvar buf: FixedArray[u8,4096]=fixed_new()')
        q=literal
        if tag=='filename':
            name,expected=args
            compare(f'web_records_filename(key: {q(name)},'+dst,expected)
        elif tag=='inline':
            html,expected=args
            call=f'web_records_inline(html: {q(html)},'+dst
            if expected is None: check(call+'!=-3')
            else: compare(call,expected)
        elif tag=='ceiling':
            file,brotli,found,value,limit,expected=args
            compare(f'web_records_ceiling(file: {q(file)},brotli: {bool_literal(brotli)},found: {bool_literal(found)},value: {value},limit: {limit},'+dst,expected)
        elif tag=='key':
            raw,expected=args
            compare(f'web_records_key(path: {q(raw)}, windows: false, '+dst,expected)
        elif tag=='lines':
            text,spans=args
            check(f'not web_records_check_lines(text: {q(text)}, cases: {q(bytes(x for row in spans for x in row))})')
        elif tag=='diagnostic':
            code,ident,title,msg,fix,expected=args
            for flag,val in [('true',title),('false',ident)]:
                compare(f'web_records_catalog(tag: {code}, title: {flag}, '+dst,val)
            compare(f'web_records_diagnostic(tag: {code},msg: {q(msg)},fix: {q(fix)},'+dst,expected)
        elif tag=='usage':
            msg,version,expected=args
            compare(f'web_usage(msg: {q(msg)},version: {q(version)},'+dst,expected)
        elif tag=='refusal':
            msg,expected=args
            compare(f'web_records_build_refusal(msg: {q(msg)},'+dst,expected)
        elif tag=='compiler':
            phase,ident,msg,explicit,expected=args
            path='app/other' if explicit else 'app/entry'
            compare(f'web_records_compiler_file(has_file: {str(explicit).lower()},file: b"app/other",entry: b"app/entry",'+dst,path)
            lines.append('\tvar name: FixedArray[u8,32]=fixed_new()')
            text=q('ab\n🐦é\nc')
            compare(f'web_records_compiler_refusal(pass: {q(phase)},id: {q(ident)},msg: {q(msg)},app: b"app",file: {q(path)},bytes: {text},read_ok: {str(not explicit).lower()},line: 2,col: 3,stop: 7,edit name: name.as_mut_slice(),'+dst,expected)
        elif tag=='compiler_id':
            ident,path,expected=args
            lines.append('\tvar name: FixedArray[u8,32]=fixed_new()')
            compare(f'web_records_compiler_refusal(pass: b"",id: {q(ident)},msg: b"/: ",app: b"//app",file: {q(path)},bytes: b"",read_ok: false,line: 2,col: 5,stop: 3,edit name: name.as_mut_slice(),'+dst,expected)
        elif tag=='compiler_edge':
            phase,base,path,ok,raw,line,col,stop,expected=args
            lines.append('\tvar name: FixedArray[u8,128]=fixed_new()')
            compare(f'web_records_compiler_refusal(pass: {q(phase)},id: b"x",msg: b"/a: b",app: {q(base)},file: {q(path)},bytes: {q(raw)},read_ok: {bool_literal(ok)},line: {line},col: {col},stop: {stop},edit name: name.as_mut_slice(),'+dst,expected)
        elif tag=='binding':
            text,line,col,stop,expected=args
            lines.append('\tvar v: FixedArray[u64,4]=fixed_new()')
            call=f'web_records_binding(text: {q(text)},line: {line},col: {col},stop: {stop},edit dst: v.as_mut_slice())'
            check(('not ' if expected else '')+call)
            if expected:
                for j,k in enumerate(['start','end','line','column']):
                    check(f'v[{j}]!={expected[k]}')
        elif tag=='path':
            app,path,display,relative=args
            lines.append(f'\tlet path={q(path)}')
            for j,(flag,result) in enumerate([('true',display),('false',relative)]):
                lines.append(f'\tlet begin{j}=web_records_path(app: {q(app)},path:,display: {flag})')
                if result is None:
                    check(f'begin{j}!=-1')
                else:
                    check(f'begin{j}<0')
                    lines.append(f'\tlet end{j}=web_records_path_end(path:,begin: as_u32(begin{j}),display: {flag})')
                    check(f'not web_records_eq(a: path.tail(as_u32(begin{j})).take(end{j}-as_u32(begin{j})),b: {q(result)})')
        elif tag=='consult':
            name,result=args
            check(f'web_records_consulted(name: {q(name)},absent: true)!={bool_literal(result)}')
        elif tag=='input_error':
            op,name,error,expected=args
            lines.append('\tvar m: FixedArray[u8,256]=fixed_new()')
            compare(f'web_records_input_error(op: {op},name: {q(name)},error: {q(error)},edit msg: m.as_mut_slice(),'+dst,expected)
        elif tag=='plan':
            nodes,regions,arms,bindings,baked,style,registry,expected=args
            assert style==1
            for key,words in zip(['nodes','regions','arms','bindings','baked'],[nodes,regions,arms,bindings,baked]):
                lines.append(f'\tvar {key}: FixedArray[u32,{len(words)}]=fixed_new()')
                for k,v in enumerate(words):
                    if v:lines.append(f'\t{key}[{k}]={v}')
            for j,css in enumerate(expected):
                call='web_records_plan(nodes: nodes.as_slice(),regions: regions.as_slice(),arms: arms.as_slice(),bindings: bindings.as_slice(),baked: baked.as_slice(),site: '+str(j)+','+dst
                if css is None:check(call+'!=0')
                else:compare(call,css)
        elif tag=='css':
            bit,expected=args
            check(f'web_records_site_css(bit: {bit})!={bool_literal(expected)}')
        elif tag=='expression':
            data,expected=args
            compare(f'web_records_expression(src: {q(data)},'+dst,expected)
        elif tag=='origin':
            value=args[0]
            role=value['kind']
            a=compact(value['range']) if role=='authored' else ''
            shared=compact(value['declaration']) if role=='shared' else ''
            applying=compact(value['applying']) if role=='shared' else ''
            fallback=compact(value['range']) if role=='component_default' else ''
            compare(f'web_records_origin(authored: {q(a)},shared: {q(shared)},applying: {q(applying)},fallback: {q(fallback)},'+dst,compact(value))
        elif tag=='site':
            session,ordinal,value=args
            site=value or {}
            source=site.get('site',{}).get('source',{})
            compare(f'web_records_sites(baked: {bool_literal(bool(site))},session: {bool_literal(session)},id: {ordinal},file: {q(site.get("file",""))},position: {q(compact(site.get("position",[])))},origins: {q(compact(site.get("origins",{})))},css: {q(compact(site.get("style_css",{})))},start: {source.get("start",0)},end: {source.get("end",0)},'+dst,compact(value))
        elif tag=='sidecar':
            (dev,ino,s,n),expected=args
            if s==-2**63: s='as_i64(as_u64(1)<<63)'
            if n==-2**63: n='as_i64(as_u64(1)<<63)'
            compare(f'web_records_sidecar(dev: {dev},ino: {ino},seconds: {s},nanos: {n},'+dst,expected)
        elif tag in ('why','receipt','receipt_raw'):
            lines.append('\tvar st: FixedArray[u32,1]=fixed_new()')
            if tag=='why':
                data,element,expected=args
                raw='No such file or directory (os error 2)' if data is None else data
                call=f'web_why(s: {q(raw)},element: {q(element)},read_ok: {bool_literal(data is not None)},'
                if isinstance(expected,dict):
                    expected={k:expected[k] for k in ['file','start','end','line','column']}
            else:
                data,expected=args
                raw='{' if data is None else data if tag=='receipt_raw' else compact(data)
                if tag=='receipt_raw':
                    lines.append('\tvar cells: FixedArray[u64,128]=fixed_new()')
                    check(f'web_records_build_fields(s: {q(raw)},edit cells: cells.as_mut_slice(),edit pool: buf.as_mut_slice())!=-3')
                call=f'web_build_record_why(s: {q(raw)},toolchain: b"tool",app: b"app",target: b"dest",app_mode: 1,dev: 0,ino: 1,seconds: -1,nanos: 2,'
            success=isinstance(expected,dict)
            compare(call+'edit status: st.as_mut_slice(),'+dst,compact(expected) if success else expected)
            check(f'st[0]!={0 if success else 5}')
        elif tag=='missing':
            compare('web_records_io(op: 0,detail: b"",'+dst,args[0])
        elif tag=='inputs':
            raw,prior,wasm,expected=args
            def span(b):
                return len(b).to_bytes(4,'little')+b
            def entry(k,kind,v):
                return span(k.encode())+bytes([kind])+span(v)
            previous=b''
            if prior:
                for k,v in sorted(prior['inputs'].items()):
                    key,value=next(iter(v.items()))
                    previous+=entry(k,1 if key=='text' else 2,value.encode())
            data=b''.join(span(k.encode())+span(bytes(v)) for k,v in sorted(raw.items()))
            urls=b''.join(span(u.encode()) for u in expected.get('enumerated_urls',[]))
            lines+=['\tvar changes: FixedArray[u8,4096]=fixed_new()','\tvar size: FixedArray[u32,1]=fixed_new()']
            has=bool_literal(bool(prior))
            wd=f'has_wasm: {bool_literal(wasm is not None)},wasm: {q(wasm or "")}'
            compare(f'web_records_inputs(raw: {q(data)},assets: b"",prev: {q(previous)},has_prev: {has},had_wasm: false,old_wasm: b"",{wd},edit changes: changes.as_mut_slice(),edit length: size.as_mut_slice(),'+dst,compact(expected['inputs']))
            b=expected['build']
            step=b['steps'][0]
            changes=compact(step['inputs'])
            check(f'size[0]!={len(changes.encode())} or not changes.as_slice().eq_at(0,{q(changes)})')
            keys=['toolchain','app','directory','build','inputs','app_data_wasm_sha256','enumerated_urls']
            ordered={k:expected[k] for k in keys if k in expected}
            ordered['build']={k:b[k] for k in ['target','key','previous_key','steps']}
            ordered['build']['steps']=[{k:step[k] for k in ['name','status','inputs']}]
            compare(f'web_records_stage(tool: b"tool",app: b"app",target: b"",key: {q(b["key"])},previous: {q(b["previous_key"] or "")},has_prev: {has},changes: {q(changes)},inputs: {q(compact(expected["inputs"]))},wasm: {q(wasm or "")},has_wasm: {bool_literal(wasm is not None)},urls: {q(urls)},dev: 0,ino: 0,seconds: 0,nanos: 0,timed: false,elapsed: 0,'+dst,compact(ordered))
        else:
            raise ValueError(tag)
        lines.append('\treturn true')
        parts.append('\n'.join(lines))
    return '\n'.join(parts)+'\n'

def stage_bounds():
    lines=['@export_abi','pub fn test_web_records_stage_bounds() -> bool:', '\tfacets no_gc, fuel','\tvar buf: FixedArray[u8,1024]=fixed_new()']
    def call(bad=None,urls=b''):
        fields=['tool','app','target','key','previous','changes','inputs','wasm']
        args=','.join(f'{k}: '+literal(b'\xff' if k==bad else b'') for k in fields)
        return 'web_records_stage('+args.replace('changes:', 'has_prev: false,changes:')+',has_wasm: false,urls: '+literal(urls)+',dev: 0,ino: 1,seconds: -2,nanos: -3,timed: true,elapsed: 17,edit dst: buf.as_mut_slice())'
    for k in ['tool','app','target','key','previous','changes','inputs','wasm']:
        lines.append('\tif '+call(k)+'!=-2: return false')
    lines.append('\tif '+call(urls=b'\1')+'!=-3: return false')
    lines.append('\tif '+call(urls=b'\1\0\0\0\xff')+'!=-2: return false')
    lines.append('\tif '+call()+'<=0: return false')
    lines.append('\treturn buf.as_slice().eq_at(0,'+literal('{"toolchain":"","app":"","directory":[0,1,-2,-3]')+') and base_find(s: buf.as_slice(),needle: '+literal('"elapsed_ms":17')+',start: 0)>=0')
    return '\n'.join(lines)

def selection_bounds():
    lines=['@export_abi','pub fn test_web_records_bounds_selection_fields() -> bool:', '\tfacets no_gc, fuel','\tvar buf: FixedArray[u8,1024]=fixed_new()']
    def write(call,expected):
        lines.append('\tif '+call+',edit dst: buf.as_mut_slice())!='+str(expected)+': return false')
    site='web_records_sites(baked: true,session: false,id: 1,'
    for kind in ['authored','shared','applying','fallback']:
        args=','.join(f'{k}: '+literal(b'\xff' if k==kind else b'') for k in ['authored','shared','applying','fallback'])
        write('web_records_origin('+args,-2)
    for kind in ['file','position','origins','css']:
        args=','.join(f'{k}: '+literal(b'\xff' if k==kind else b'') for k in ['file','position','origins','css'])
        write(site+args+',start: 0,end: 0',-2)
    write(site+'file: b"",position: b"[]",origins: b"{}",css: b"{\x5c\x22a\x5c\x22:1}",start: 0,end: 0',len('{"file":"","origins":{},"position":[],"site":{"source":{"end":0,"file":0,"start":0},"tokens":[]},"style_css":{"a":1}}'))
    def n(i):return i.to_bytes(4,'little')
    def part(b):return n(len(b))+b
    prefix=part(b'a')+part(b'1')+n(2)
    item=part(b'null')+part(b'v')+part(b'[]')
    raw=prefix+item+item+n(0)
    for data in [prefix[:-1],prefix,raw[:-1],raw[:-4]+n(1)]:
        write('web_records_expression(src: '+literal(data),-3)
    expr='JSON.stringify({"a":{winner:1,inputs:['+','.join(['{kind:"condition",name:null,value:v,reads:[]}']*2)+'],guards:[]}})'
    write('web_records_expression(src: '+literal(raw),len(expr))
    lines.append('\treturn buf.as_slice().eq_at(0,'+literal(expr)+')')
    return '\n'.join(lines)

def record_bounds():
    lines=['@export_abi','pub fn test_web_records_bounds_directory() -> bool:', '\tfacets no_gc, fuel','\tvar buf: FixedArray[u8,256]=fixed_new()','\tvar st: FixedArray[u32,1]=fixed_new()']
    build=dict(target='dest',key='k',previous_key=None,steps=[dict(name='publication',status='rebuilt',inputs=[])])
    valid=dict(toolchain='tool',app='app',directory=[0,1,-1,2**63-1],inputs={},build=build)
    for i,changes in enumerate([{},dict(enumerated_urls={}),dict(directory=[-1,1,-1,2]),dict(directory=[0,-1,-1,2]),dict(directory=[0,1,-1,2**63])]):
        data=compact(dict(valid,**changes))
        expect=compact(build) if i==0 else 'The build record is truncated or invalid'
        call='\tif web_build_record_why(s: '+literal(data)+',toolchain: b"tool",app: b"app",target: b"dest",app_mode: 1,dev: 0,ino: 1,seconds: -1,nanos: 9223372036854775807,edit status: st.as_mut_slice(),edit dst: '
        if i==0:
            lines.append(call+f'buf.as_mut_slice().take_mut({len(expect)-1}))!=-1 or st[0]!=5: return false')
            lines.append(call+f'buf.as_mut_slice().take_mut({len(expect)}))!={len(expect)} or st[0]!=0: return false')
        lines.append(call+f'buf.as_mut_slice())!={len(expect)}: return false')
        lines.append('\tif not buf.as_slice().eq_at(0,'+literal(expect)+'): return false')
    lines.append('\treturn web_records_io(op: 1,detail: b"\\xff",edit dst: buf.as_mut_slice())==-2')
    return '\n'.join(lines)

def typed_receipt(rows):
    # The field tape has typed Rust consumers. Check each scalar against
    # the pinned BuildRecord and Receipt, including omitted optionals.
    parts=[]
    for i,(tag,*args) in enumerate(rows):
        if tag!='receipt' or not isinstance(args[1],dict): continue
        raw,b=args
        data=raw
        if isinstance(raw,list):
            data=dict(zip(('toolchain','app','directory','build','inputs','app_data_wasm_sha256','enumerated_urls'),raw))
        st=b['steps'][0]
        values=[b['target'],b['key'],b['previous_key'],st['name'],st['status'],st.get('reason'),st.get('elapsed_ms'),len(st['inputs'])]
        for change in st['inputs']:
            values.extend([change['file'],*(change['range'] or [None])])
        urls=data.get('enumerated_urls',[])
        values.extend([data.get('app_data_wasm_sha256'),len(urls),*urls,len(data['inputs'])])
        for file,row in sorted(data['inputs'].items()):
            values.extend([file,1 if 'text' in row else 2,next(iter(row.values()))])
        product=b.get('publication')
        if product is None: values.append(None)
        else:
            values.append(len(product['selection']))
            for name,v in sorted(product['selection'].items()): values.extend([name,v])
            for key in ['cache_key','executable_bytes','bundle_bytes','open_reused','reinstalled']:
                values.append(product.get(key))
            change=product.get('plan_replaced_in_place')
            if change: values.extend([change['file'],*(change['range'] or [None])])
            else: values.append(None)
            values.append(product.get('live_plan_revision'))
        cells=[]
        pool=bytearray()
        for v in values:
            if v is None: cells.extend([7,0])
            elif isinstance(v,str):
                start=len(pool)
                pool.extend(v.encode())
                cells.extend([6,start|(len(pool)<<32)])
            else: cells.extend([9,int(v)])
        lines=['@export_abi',f'pub fn test_web_records_fields_{i}() -> bool:', '\tfacets no_gc, fuel',
               f'\tvar c: FixedArray[u64,{len(cells)}]=fixed_new()',
               f'\tvar b: FixedArray[u8,{len(pool)}]=fixed_new()',f'\tlet data={literal(compact(raw))}']
        lines.append(f'\tif web_records_build_fields(s: data,edit cells: c.as_mut_slice(),edit pool: b.as_mut_slice())!={len(cells)}: return false')
        for j,n in enumerate(cells):
            lines.append(f'\tif c[{j}]!=((as_u64({n>>32})<<32)|{n&0xffffffff}): return false')
        lines.extend([f'\tif not b.as_slice().eq_at(0,{literal(pool)}): return false',
            f'\tif web_records_build_fields(s: data,edit cells: c.as_mut_slice().take_mut({len(cells)-1}),edit pool: b.as_mut_slice())!=-1: return false',
            f'\treturn web_records_build_fields(s: data,edit cells: c.as_mut_slice(),edit pool: b.as_mut_slice().take_mut({len(pool)-1}))==-1'])
        parts.append('\n'.join(lines))
    return '\n'.join(parts)

def limited_reader():
    # Exercise allocation refusal without starving the host. This second
    # copy is generated from the source under test, including any mutation.
    source=Path('provenance.lsrk').read_text()
    i=source.index('pub fn web_why(')
    body=source[i:].split('\n\n',1)[0].replace('pub fn web_why(', 'fn web_records_limited_why(')
    assert 'arena_new(0)' in body
    return body.replace('arena_new(0)','arena_new(1)')

def invalid_fields(rows):
    # Reuse malformed documents from the original reader. Vary one
    # desktop field at a time so an earlier failure cannot mask it.
    import copy
    documents=[]
    for tag,*args in rows:
        if tag=='receipt' and args[0] and isinstance(args[1],str) and (
            'truncated' in args[1] or 'publication step' in args[1]):
            documents.append((args[0],False))
    original=next(d for tag,d,*rest in rows if tag=='receipt' and d and
                  isinstance(d['build'].get('publication'),dict) and
                  d['build']['publication'].get('reinstalled'))
    for field,items in [
        ('selection',[(None,False),({'key':1},False),([],False)]),
        ('cache_key',[(0,False)]),
        ('executable_bytes',[(None,False)]),
        ('bundle_bytes',[(-1,False)]),
        ('open_reused',[(None,True),(True,True),(0,False)]),
        ('reinstalled',[(None,False),('n',False),(False,True)]),
        ('live_plan_revision',[(None,True),(False,False)]),
        ('plan_replaced_in_place',[(None,True),({'file':'x'},True),({},False)])]:
        for value,valid in items:
            item=copy.deepcopy(original)
            item['build']['publication'][field]=value
            documents.append((item,valid))
    parts=[]
    for i,(doc,valid) in enumerate(documents):
        guard='>0' if valid else '==-3'
        parts.append(f'''@export_abi
pub fn test_web_records_fields_invalid_{i}() -> bool:
	facets no_gc, fuel
	var cells: FixedArray[u64,128]=fixed_new()
	var pool: FixedArray[u8,512]=fixed_new()
	return web_records_build_fields(s: {literal(compact(doc))},edit cells: cells.as_mut_slice(),edit pool: pool.as_mut_slice()){guard}''')
    return '\n'.join(parts)

def table_cases(rows):
    # The why corpus includes the bytes written by the original derive.
    data=next(v[1] for v in rows if v[0]=='why' and isinstance(v[3],dict))
    doc=json.loads(data)
    text=b''
    words=[]
    for key,r in doc['elements'].items():
        text+=key.encode()
        words.append(len(text))
        text+=r['file'].encode()
        words.extend([len(text),r['start'],r['end'],r['line'],r['column']])
    sizes='\n'.join(f'\trows[{i}]={word}' for i,word in enumerate(words))
    return f'''@export_abi
pub fn test_web_records_table_derive() -> bool:
	facets no_gc, fuel
	var rows: FixedArray[u64,{len(words)}]=fixed_new()
{sizes}
	var buf: FixedArray[u8,{len(data.encode())}]=fixed_new()
	let n=web_records_table(version: {doc['version']},hash: {literal(doc['inputs_sha256'])},text: {literal(text)},rows: rows.as_slice(),edit dst: buf.as_mut_slice())
	return n=={len(data.encode())} and buf.as_slice().eq_at(0,{literal(data)})
'''
