def pairs(a,b):
    if len(a)!=len(b):
        raise ValueError("unpaired replay columns")
    return zip(a,b)

def literal(hexadecimal):
    return 'b"'+''.join(f'\\x{b:02x}' for b in bytes.fromhex(hexadecimal.replace('-','')))+'"'

def array(name, values, kind='u64'):
    assert values
    return [f'var {name}: FixedArray[{kind}, {len(values)}]=fixed_new()']+[
        f'{name}[{i}]={v}' for i,v in enumerate(values) if int(v)]

def fixture(op,v):
    if op=="author": return author_test(v)
    if op in ("pages","activity","deny"): return marks_test(op,v)
    if op=="empty": return zero_width(v)
    if op=="message": return diagnostic(v)
    if op=='layout':
        return ['var work: FixedArray[u64, 64]=fixed_new()',
            f'let s=gc_schema_check_layouts(src: {literal(v[0])}, one_map: {v[1]}, edit work: work.as_mut_slice())',
            f'return s.code=={v[2]} and (s.code==0 or (s.first==2 and s.second==1))']
    if op=='metadata': return metadata_test(v)
    if op=='path': return path_test(v)
    if op=='evolve': return evolve_test(v)
    if op=='rows': return row_test(v)
    if op=='policy':
        return [f'return gc_schema_policy(hz: {v[0]}, rows: {v[1]})=={v[2]}']
    if op=='hz':
        return [f'return gc_registration_tick_rate(gc_registration_new())=={v[0]}']
    if op in ('admit','describe'):
        rows,text,*rest = v
        raw = rows.split(',')
        data = bytes.fromhex(text)
        result = array('rows',raw)
        makers = rest[0] if op=='admit' else '0'
        result += [f'var table: FixedArray[u32, {len(raw)*2}]=fixed_new()',
                   f'let s=gc_schema_new(hz: 60, page_rows: 512, rows: rows.as_slice(), text: {literal(text)}, makers: {makers}, edit table: table.as_mut_slice())']
        if op=='admit':
            _,code,x,y=rest
            result.append(f'if s.code!={code}: return false')
            for field,value in [('first',x),('second',y)]:
                if value=='-': continue
                if code=='7':
                    result.append(f'if s.{field}!={value}: return false')
                elif code in ('8','9') or field=='second' and code=='6':
                    result.append(f'if rows[s.{field}*4+1]!={value}: return false')
                else:
                    name = literal(value)
                    result.append(f'if not gc_schema_expect_name(rows: rows.as_slice(), text: {literal(text)}, row: s.{field}, expected: {name}): return false')
        else:
            saved,resources,hz,chance,ga,ie,da,di=rest
            result += ['if s.code!=0: return false',
                f'let args=GcHandle(slot: 0, generation: as_u32(gd_fnv1a({literal(ga)})))',
                f'let events=GcHandle(slot: 1, generation: as_u32(gd_fnv1a({literal(ie)})))',
                'let d=gc_schema_description(s:, reg: gc_registration_new(), args:, events:)',
                f'if d.tick_rate!={hz} or d.chance!={chance}: return false',
                'let a=d.arguments','let e=d.input_shapes',
                f'if a.slot!=0 or a.generation!=as_u32(gd_fnv1a({literal(da)})): return false',
                f'if e.slot!=1 or e.generation!=as_u32(gd_fnv1a({literal(di)})): return false']
            for field, lane, ids in [('saved',3,saved),('resources',4,resources)]:
                ids = [] if ids=='-' else ids.split(',')
                result.append(f'if s.{field}!={len(ids)}: return false')
                for i,id in enumerate(ids):
                    result.append(f'if rows[table[{8*i+lane}]*4+1]!={id}: return false')
        return result+['return true']
    return engine_test(op,v)

def generate(vectors):
    tests=[]
    for i,line in enumerate(vectors.splitlines()):
        op,*v=line.split()
        body='\n\t'.join(fixture(op,v))
        tests.append(f'pub fn test_gc_schema_{op}_{i}() -> bool:\n\t{body}\n')
    return tests

def row_test(v):
    shape,caps,count,src,store,payload,code,at,why,ty,tag,expected=v
    sizes=caps.split(',')
    return array('caps',sizes,'u32')+[
        f'var nodes: FixedArray[u64, {8*len(sizes)}]=fixed_new()',
        f'var scratch: FixedArray[u8, {max(1,len(src)//2)}]=fixed_new()',
        f'let r=gc_registration_read_rows(shape: {literal(shape)}, caps: caps.as_slice(), count: {count}, src: {literal(src)}, store_run: {store}, payload: {payload}, offset: 64, edit nodes: nodes.as_mut_slice(), edit scratch: scratch.as_mut_slice())',
        f'if r.code!={code} or r.at!={at} or r.why!={why} or r.ty!={ty} or r.tag!={tag}: return false',
        f'return gc_schema_bytes(got: scratch.as_slice(), expected: {literal(expected)}, count: r.written)']

def engine_test(op,v):
    if op=='write':
        command,bound,held,target,allowed=v
        return [f'return gc_engine_write(op: {command}, bound: {bound}, held: {held}, list: {target}, ignore_key: false)=={allowed}']
    if op=='changed':
        return [f'return gc_engine_marks_changed(present: {v[0]}, live: {v[1]})=={v[2]}']
    if op=='digest':
        return [f'return gc_engine_resource_digest({literal(v[0])})=={v[1]}']
    if op=='effect':
        return [f'let e=gc_engine_derived_capability_invalidate({v[0]})',
                f'return e.status==0 and e.invalidate=={v[1]} and e.bytes=={v[2]}']
    if op=='lookup':
        data,text,ids,names=v
        result=array('rows',data.split(','))+[f'let text={literal(text)}']
        for i,(id,name) in enumerate(pairs(ids.split(','),names.split(','))):
            result.append(f'let at{i}=gc_schema_name(rows: rows.as_slice(), id: {id})')
            if name=='-':
                result.append(f'if at{i}!=GC_SCHEMA_NONE: return false')
            else:
                result.append(f'if not gc_schema_expect_name(rows: rows.as_slice(), text:, row: at{i}, expected: {literal(name)}): return false')
        return result+['return true']
    raise ValueError(op)

def metadata_test(v):
    mode,name,short,declared,unit,value,n,m,content,x,y,z,w,flag,outer,inner=v
    expected=[s.replace('-','') for s in [x,y,z,w]]
    lengths=[len(''.join(expected[:i]))//2 for i in [1,2,3]]
    root=0 if declared=='-' else 4
    return (array('kinds',[root,0,2,2,0],'u32')+array('counts',[2,0,0,0,0],'u32')
        +array('children',[1,0,3,4,0],'u32')+array('limits',[0,0,n,m,0],'u32')+[
        'var caps: FixedArray[u32, 2]=fixed_new()',
        'caps[0]=4294967295','caps[1]=4294967295',
        'let count=gc_schema_caps(kinds: kinds.as_slice(), limits: limits.as_slice(), children: children.as_slice(), counts: counts.as_slice(), field: 1, edit dst: caps.as_mut_slice())',
        f'if count!={2 if root else 0}: return false',
        'var page: FixedArray[u8, 128]=fixed_new()',
        f'let r=gc_resource_entry_of(mode: {mode}, name: {literal(name)}, short_name: {literal(short)}, declared: {literal(declared)}, units: {literal(unit)}, value: {literal(value)}, has_default: {str(value!="-").lower()}, outer: caps[0], inner: caps[1], edit page: page.as_mut_slice())',
        f'if r.content!={content} or r.defaulted!={flag} or r.outer!={outer} or r.inner!={inner}: return false',
        f'if r.short_end!={lengths[0]} or r.name_end!={lengths[1]} or r.unit_end!={lengths[2]}: return false',
        f'return gc_schema_bytes(got: page.as_slice(), expected: {literal("".join(expected))}, count: r.end)'])

def path_test(v):
    header,names,a,b,left,right,path,depth=v
    return ['var nodes: FixedArray[u64, 256]=fixed_new()',
        f'let s=gd_shape_decode(src: {literal(header)}, edit nodes: nodes.as_mut_slice())',
        'if s.code!=0: return false',
        'var x=gd_reader()','var y=gd_reader()',
        'var l: FixedArray[u8, 64]=fixed_new()','var r: FixedArray[u8, 64]=fixed_new()',
        'var keys: FixedArray[u32, 16]=fixed_new()','var text: FixedArray[u8, 64]=fixed_new()',
        f'let names={literal(names)}',
        f'let depth=gd_view(nodes: nodes.as_slice(), names:, x: {literal(a)}, y: {literal(b)}, edit a: x, edit b: y, edit left: l.as_mut_slice(), edit right: r.as_mut_slice(), edit path: keys.as_mut_slice(), diff: true)',
        f'if x.code!=0 or y.code!=0 or depth!={depth}: return false',
        f'if not gc_schema_bytes(got: l.as_slice(), expected: {literal(left)}, count: x.written): return false',
        f'if not gc_schema_bytes(got: r.as_slice(), expected: {literal(right)}, count: y.written): return false',
        'let all=keys.as_slice()',
        'let n=gd_path_names(nodes: nodes.as_slice(), names:, path: all.take(depth), edit dst: text.as_mut_slice())',
        f'if not gc_schema_bytes(got: text.as_slice(), expected: {literal(path)}, count: n): return false',
        'var graph: FixedArray[u64, 1024]=fixed_new()','var labels: FixedArray[u8, 128]=fixed_new()',
        'var result: FixedArray[u8, 64]=fixed_new()',
        f'let written=gc_schema_retained(wire: {literal(header)}, names:, pool: {literal(a+b)}, split: {len(a)//2}, edit words: graph.as_mut_slice(), edit labels: labels.as_mut_slice(), edit dst: result.as_mut_slice())',
        f'return gc_schema_bytes(got: result.as_slice(), expected: {literal(path)}, count: written)']

def evolve_test(v):
    old,new,src,defaults,code,ty,tag,answer=v
    body=['var a: FixedArray[u64, 64]=fixed_new()','var b: FixedArray[u64, 64]=fixed_new()',
        'var empty: FixedArray[u64, 1]=fixed_new()','let none=empty.as_slice()',
        f'let x=gd_shape_decode(src: {literal(old)}, edit nodes: a.as_mut_slice())',
        f'let y=gd_shape_decode(src: {literal(new)}, edit nodes: b.as_mut_slice())',
        'if x.code!=0 or y.code!=0: return false',
        'var offsets: FixedArray[u32, 8]=fixed_new()',
        'let e=gd_evolved(old: a.as_slice(), now: b.as_slice(), retired: none.take(0), edit mapping: offsets.as_mut_slice(), ty: 0)',
        f'if e.code!={code} or e.ty!={ty} or e.tag!={tag}: return false']
    if code!='0': return body+['return true']
    return body+['var output: FixedArray[u8, 32]=fixed_new()',
        f'let d=gd_decode(old: a.as_slice(), now: b.as_slice(), src: {literal(src)}, defaults: {literal(defaults)}, edit dst: output.as_mut_slice(), edit offsets: offsets.as_mut_slice(), fault: 0, read_limit: 99)',
        f'return d.code==0 and gc_schema_bytes(got: output.as_slice(), expected: {literal(answer)}, count: d.written)']

def diagnostic(v):
    code, name, other, first, second, result = v
    return ['var dst: FixedArray[u8, 512]=fixed_new()',
            f'let n=gc_schema_message(code: {code}, name: {literal(name)}, other: {literal(other)}, first: {first}, second: {second}, edit dst: dst.as_mut_slice())',
            f'return gc_schema_bytes(got: dst.as_slice(), expected: {literal(result)}, count: n)']

def zero_width(v):
    shape, data, ok, end, show, diff = v
    rows = ['var nodes: FixedArray[u64, 16]=fixed_new()',
            f'let s=gd_shape_decode(src: {literal(shape)}, edit nodes: nodes.as_mut_slice())',
            'if s.code!=0: return false',
            f'let src={literal(data)}',
            'let r=gd_skip_value(nodes: nodes.as_slice(), src:, fault: 0)',
            f'if (r.code==0)!={ok} or r.pos!={end}: return false',
            'var l: FixedArray[u8, 64]=fixed_new()',
            'var b: FixedArray[u8, 64]=fixed_new()',
            'var p: FixedArray[u32, 4]=fixed_new()']
    for i, (compare, answer) in enumerate([('false',show),('true',diff)]):
        rows += [f'var x{i}=gd_reader()', f'var y{i}=gd_reader()',
                 f'let n{i}=gd_view(nodes: nodes.as_slice(), names: b"", x: src, y: src, edit a: x{i}, edit b: y{i}, edit left: l.as_mut_slice(), edit right: b.as_mut_slice(), edit path: p.as_mut_slice(), diff: {compare})',
                 f'if (x{i}.code==0 and y{i}.code==0)!={answer}: return false']
    return rows+['return true']

def marks_test(op,v):
    if op=='deny':
        owner,name,cap,answer=v
        return ['var dst: FixedArray[u8, 512]=fixed_new()',
                f'let n=gc_engine_denial(owner: {owner}, name: {literal(name)}, capability: {literal(cap)}, edit dst: dst.as_mut_slice())',
                f'return gc_schema_bytes(got: dst.as_slice(), expected: {literal(answer)}, count: n)']
    if op=='pages':
        rows,src,result=v
        ids,expected=src.split(','),result.split(',')
        return array('ids',ids,'u32')+array('want',expected,'u32')+[
            'var run: FixedArray[u32, 3]=fixed_new()', 'var used: u32=0',
            f'for i in 0..<{len(ids)+1}:',
            '\tvar index: u32=0',
            f'\tif i<{len(ids)}: index=ids[i]',
            f'\tlet p=gc_engine_marks_changed_pages(rows: {rows}, index:, drain: i=={len(ids)}, edit run: run.as_mut_slice())',
            '\tif p.code==0: continue',
            f'\tif p.code!=1 or used>={len(expected)}: return false',
            '\tif p.page!=want[used] or p.first!=want[used+1] or p.end!=want[used+2]: return false',
            '\tused+=3',
            f'return used=={len(expected)}']
    src,rows,expected,resources,samples=v
    assert samples=='-'
    ids=src.split(',')
    want=expected.split(',')
    def event(tag):
        return f'gc_engine_activity_step(columns: 1, resources: 1, skip: false, event: {tag}, index: 0, generation: 0, edit state: s.as_mut_slice())'
    return array('ids',ids)+array('want',want)+[
        'var s: FixedArray[u64, 12]=fixed_new()',
        f'if {event(0)}!=1: return false',
        f'for i in 0..<{len(ids)//2}:',
        '\tvar command: u32=2',
        '\tif ids[2*i+1]==18446744073709551615: command=1',
        '\tif gc_engine_activity_step(columns: 1, resources: 1, skip: false, event: command, index: as_u32(ids[2*i]), generation: as_u32(ids[2*i+1]), edit state: s.as_mut_slice())!=1: return false',
        f'if {event(3)}!=3: return false',
        f'if s[0]!=0 or s[1]!={rows} or s[2]!={len(want)}: return false',
        f'for i in 0..<{len(want)}:',
        '\tif s[i+4]!=want[i]: return false',
        f'if {event(5)}!=2: return false',
        f'if {event(4)}!=3: return false',
        f'if s[0]!=1 or s[1]!={resources} or s[2]!=0: return false',
        f'return {event(5)}==0']

def author_test(v):
    fmt,hz,chance,*tables,text,digest,encoded=v
    params=[]
    body=[]
    for label,table in pairs(['lists','columns','tools','nodes','members','names','assets'],tables):
        length=len(table)//16
        body.append(f'var {label}: FixedArray[u64, {max(1,length)}]=fixed_new()')
        if length:
            body.append(f'if not gc_schema_unpack(src: {literal(table)}, edit words: {label}.as_mut_slice()): return false')
        params.append(f'{label}: {label}.as_slice()'+('' if length else '.take(0)'))
    n=len(encoded)//2
    params=', '.join(params)
    return body+[
        f'let header=GcAuthoringDescription(format: {fmt}, hz: {hz}, chance: {chance})',
        f'var dst: FixedArray[u8, {n}]=fixed_new()',
        f'let count=gc_authoring_description_unchecked(header:, {params}, text: {literal(text)}, keep_names: true, edit dst: dst.as_mut_slice())',
        f'if not gc_schema_bytes(got: dst.as_slice(), expected: {literal(encoded)}, count: count): return false',
        f'return gc_authoring_description_digest(dst.as_slice())=={digest}']
