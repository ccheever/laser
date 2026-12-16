import json
from pathlib import Path
def literal(s):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def test(row):
    if row.startswith('['): return private(json.loads(row))
    tag,data=row.split(' ',1)
    if tag=='B':
        b,n,v=data.split()
        return [f'if cl_package_band_line(band: {b}, line: {n})!={v}: return false',f'return cl_theme_banded(band: {b}, line: {n}, checked: false)=={v}']
    if tag=='L':
        n,v=data.split()
        return [f'return cl_theme_packages_band({n})==0x{int(v):016x}']
    if tag=='U':
        msg,v=data.split('\t')
        return ['var buf: FixedArray[u8,256]=fixed_new()',
                f'let n=cl_package_unband(message: {literal(msg)}, edit dst: buf.as_mut_slice().take_mut({len(msg.encode())}))',
                f'return n=={len(v.encode())} and buf.as_slice().eq_at(0,{literal(v)})']
    raise ValueError(row)

def replay(rows):
    bodies=[test(r) for r in rows]
    bodies.append(['var dst: FixedArray[u8,4]=fixed_new()',
                   'if cl_package_unband(message: b"abcde", edit dst: dst.as_mut_slice())!=CL_NONE: return false',
                   'return cl_package_unband(message: b"\\xff", edit dst: dst.as_mut_slice())==CL_NONE and dst[0]==0'])
    bodies.extend([
        ['var b: FixedArray[u8,3]=fixed_new()',
         'if cl_theme_synthetic(i: 10, edit text: b.as_mut_slice())!=0x4000000a00000003: return false',
         'if not b.as_slice().eq_at(0,b"~10"): return false',
         'return cl_theme_synthetic(i: CL_NONE, edit text: b.as_mut_slice())==0xffffffffffffffff'],
        ['var a: FixedArray[u32,1]=fixed_new()', 'var b: FixedArray[u32,1]=fixed_new()', 'var c: FixedArray[u32,1]=fixed_new()',
         'a[0]=1073741825',
         'return cl_theme_fold(strict: b"x", lines: a.as_slice(), edit said: b.as_mut_slice(), edit kept: c.as_mut_slice())==0xffffffffffffffff'],
        ['var a: FixedArray[u32,8]=fixed_new()', 'var b: FixedArray[u32,5]=fixed_new()', 'var c: FixedArray[u32,3]=fixed_new()', 'var v: FixedArray[u64,1]=fixed_new()',
         'a[7]=1',
         'if cl_theme_one_scheme_tokens(app: 1, keys: 1, rows: a.as_slice(), values: v.as_slice(), edit scratch: b.as_mut_slice().take_mut(4), edit result: c.as_mut_slice())!=CL_NONE: return false',
         'if cl_theme_one_scheme_tokens(app: 1, keys: 1, rows: a.as_slice().take(7), values: v.as_slice(), edit scratch: b.as_mut_slice(), edit result: c.as_mut_slice())!=CL_NONE: return false',
         'a[4]=1',
         'return cl_theme_one_scheme_tokens(app: 1, keys: 1, rows: a.as_slice(), values: v.as_slice(), edit scratch: b.as_mut_slice(), edit result: c.as_mut_slice())==CL_NONE'],

        ['var buf: FixedArray[u32,1]=fixed_new()', 'return cl_theme_scan_words(text: b"x", edit ranges: buf.as_mut_slice())==CL_NONE'],
        ['var buf: FixedArray[u32,1]=fixed_new()', 'return cl_theme_scan_words(text: b"\\xff", edit ranges: buf.as_mut_slice())==CL_NONE'],
        ['var buf: FixedArray[u32,1]=fixed_new()', 'return cl_theme_retained_scan(keep: true, stop: false, declared: 0, views: 0, carried: 0, offer: buf.as_slice())==CL_NONE'],
        ['var buf: FixedArray[u8,5]=fixed_new()', 'var seen: FixedArray[u8,1]=fixed_new()', 'return cl_theme_check_pins(text: b"a=b", axes: b"x", edit seen: seen.as_mut_slice(), edit dst: buf.as_mut_slice())==CL_NONE']
    ])
    guards=Path(__file__).with_name('guards.lsrk').read_text() if any(r.startswith(('["role"', '["literals"')) for r in rows) else ''
    if any(r.startswith('["retain"') for r in rows): guards+="\n"+Path(__file__).with_name("capture.lsrk").read_text()
    if any(r.startswith('["mentions"') for r in rows): guards+="\n"+Path(__file__).with_name("mention_checks.lsrk").read_text()
    if any(r.startswith('["condition"') for r in rows): guards+="\n"+Path(__file__).with_name("condition_checks.lsrk").read_text()
    if any(r.startswith('["lint"') for r in rows): guards+="\n"+Path(__file__).with_name("lint_checks.lsrk").read_text()
    if any(r.startswith('["literals"') for r in rows): guards+="\n"+Path(__file__).with_name("literal_checks.lsrk").read_text()
    if any(r.startswith('["bind"') for r in rows): guards+="\n"+Path(__file__).with_name("entry_checks.lsrk").read_text()
    if any(r.startswith('["merge"') for r in rows): guards+="\n"+Path(__file__).with_name("merge_checks.lsrk").read_text()
    if any(r.startswith('["scheme"') for r in rows): guards+="\n"+Path(__file__).with_name("alpha.lsrk").read_text()
    if any(r.startswith('["pkgerr"') for r in rows): guards+='\n'+Path(__file__).with_name('message_checks.lsrk').read_text()
    if any(r.startswith('["read"') for r in rows): guards+='\n'+Path(__file__).with_name('read_checks.lsrk').read_text()
    if any(r.startswith('["read"') for r in rows): guards+='\n'+Path(__file__).with_name('visit_checks.lsrk').read_text()
    if any(r.startswith('["keys"') for r in rows): guards+='\n'+Path(__file__).with_name('index_checks.lsrk').read_text()
    if any(r.startswith('["document"') for r in rows): guards+="\n"+Path(__file__).with_name("document_checks.lsrk").read_text()
    if any(r.startswith('["walk"') for r in rows): guards+="\n"+Path(__file__).with_name("forest_checks.lsrk").read_text()
    return '\n'+Path(__file__).with_name('boundary.lsrk').read_text()+guards+''.join(f'\npub fn test_cl_design_{i}() -> bool:\n  facets fuel\n  '+'\n  '.join(body)+'\n' for i,body in enumerate(bodies))

def byte_string(data):
    return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'

def boolean(x):
    return 'true' if x else 'false'

def le(n):
    return n.to_bytes(4,'little')

def packed(text):
    return le(len(text.encode()))+text.encode()

def array(name,values):
    return [f'var {name}: FixedArray[u32,{max(1,len(values))}]=fixed_new()']+[
        f'{name}[{i}]={value}' for i,value in enumerate(values)]

def private(case):
    tag,*data=case
    if tag=='scale_names':
        names,query,want=data
        ns=byte_string(b''.join(packed(x) for x in names))
        prefix=b''.join(le(len(x.encode()))+le(0)+x.encode() for x in names)
        text='|'.join(want or [])
        call=f'cl_theme_scale_names(names: {ns},query: {literal(query)},edit data: buf.as_mut_slice(),edit dst: dst.as_mut_slice())'
        body=['var buf: FixedArray[u8,128]=fixed_new()','var dst: FixedArray[u8,128]=fixed_new()']
        if names and query=='space.xs':
            for bad in (call.replace('buf.as_mut_slice()','buf.as_mut_slice().take_mut(1)'),
                        call.replace('dst.as_mut_slice()','dst.as_mut_slice().take_mut(1)'),
                        call.replace(ns,'b"x"')):
                body.append(f'if {bad}!=0xffffffffffffffff: return false')
        return body+[f'if {call}!=0x{(len(prefix)<<32)+len(text):016x}: return false',
            f'return buf.as_slice().eq_at(0,{byte_string(prefix)}) and dst.as_slice().eq_at(0,{literal(text)})']
    if tag=='scale_batch':
        kind,values,expanded,locations,refused=data
        packet=byte_string(b''.join(packed(x) for x in values))
        body=[f'var {k}: FixedArray[u8,{n}]=fixed_new()' for k,n in
            [('buf',2048),('request',64),('expr',128),('scratch',512),('css',448),('dst',512)]]
        body+=[f'var {k}: FixedArray[u32,{n}]=fixed_new()' for k,n in [('plan',24),('replies',6),('ranges',32)]]
        def run(job,key):
            return f'cl_theme_scale_tuples(job: {job},kind: {kind},packet: {packet},key: {literal(key)},edit data: buf.as_mut_slice(),edit request: request.as_mut_slice(),edit expr: expr.as_mut_slice(),edit scratch: scratch.as_mut_slice(),edit css: css.as_mut_slice(),edit dst: dst.as_mut_slice(),edit plan: plan.as_mut_slice(),edit replies: replies.as_mut_slice(),edit ranges: ranges.as_mut_slice())'
        message=refused[1] if refused else ''
        call=run(0,'gap')
        body.append(f'if {call}!={len(message.encode())}: return false')
        if refused:
            code=['','forma-kind','forma-base-expression'].index(refused[0])
            body.append(f'if ranges[0]!={code} or not dst.as_slice().eq_at(0,{literal(message)}): return false')
            for k in ('ranges','dst'):
                bad=call.replace(k+'.as_mut_slice()',k+'.as_mut_slice().take_mut(0)')
                body.append(f'if {bad}!=CL_NONE: return false')
        body.append(f'if {run(1,"")}!={len(expanded)}: return false')
        for i,v in enumerate(expanded):
            body.append(f'if ranges[{2*i+1}]!=ranges[{2*i}]+{len(v.encode())} or not buf.as_slice().eq_at(ranges[{2*i}],{literal(v)}): return false')
        for v,place in zip(expanded,locations):
            body.append(f'if {run(2,v)}!={len((place or "").encode())}: return false')
            if place: body.append(f'if not dst.as_slice().eq_at(0,{literal(place)}): return false')
        if values and values[0]=='calc(space.xs + 1px)':
            for before,after in [('job: 0','job: 3'),('kind: 1','kind: 4'),(packet,'b"x"'),
                                 ('buf.as_mut_slice()','buf.as_mut_slice().take_mut(1)')]:
                body.append(f'if {call.replace(before,after)}!=CL_NONE: return false')
        return body+[f'return {run(2,"absent")}==0']
    if tag=='paint':
        active,text,want=data
        profiles=byte_string(packed('--brand')) if active else 'b""'
        body=[f'var scratch: FixedArray[u8,{len(text.encode())}]=fixed_new()']
        call=f'cl_theme_color_read(text: {literal(text)},profiles: {profiles},limited: false,edit scratch: scratch.as_mut_slice())'
        if active and text=='color(--brand 1 0 0)':
            for bad,answer in [(call.replace('limited: false','limited: true'),'0'),
                               (call.replace('scratch.as_mut_slice()', 'scratch.as_mut_slice().take_mut(0)'),'CL_NONE')]:
                body.append(f'if {bad}!={answer}: return false')
        return body+[f'return {call}=={int(want)}']
    if tag=='scope_ident':
        kind,depth,want=data
        index=[9,4,5,2,1,3,6,0,0,0,8][kind]
        keys=[0,kind,index,0,0,10,1,1]
        frames=[0,8]
        types=[1,2,0,3,0,0,0,5,0,0,0]
        if depth: frames.extend([1,8])
        if depth==2:
            frames.extend([1,12])
            keys.extend([0,9,0,2])
            types[1]=3
            types.extend([4,0,0,0])
        body=array('types',types)+array('frames',frames)+array('rows',keys)
        body+=['var scopes: FixedArray[u32,19]=fixed_new()','var bindings: FixedArray[u32,12]=fixed_new()']
        call=f'cl_theme_scan_ident(component: 1,name: {2 if depth==3 else 0},root: rows.as_slice().take(0),frames: frames.as_slice(),rows: rows.as_slice(),types: types.as_slice(),edit scopes: scopes.as_mut_slice(),edit bindings: bindings.as_mut_slice())'
        if not kind and not depth:
            # Exercise both internal statuses before the public guard
            # can mask an invalid frame or a conflicting checked reply.
            scope=call.replace('cl_theme_scan_ident(component: 1,name: 0,','cl_design_scope(component: 1,')
            body+=['frames[0]=3',f'if {scope}!=CL_NONE: return false','frames[0]=0',f'if {scope}!=1: return false']
            body+=array('file',[1,2,1,1,1,1,0])+array('entry',[0,1,1,0,0,1,0,0,0])
            answer='cl_design_ident_reply(file: file.as_slice(),entries: entry.as_slice(),scopes: scopes.as_slice(),bindings: bindings.as_slice(),types: types.as_slice(),generation: 1,occurrence: 0,scope: 1,name: 0)'
            body+=[f'if {answer}!=CL_NONE: return false','entry[2]=0',f'if {answer}!=1: return false']
            body+=array('root',[0,1,0,0,0,0,0,0,4294967295,0,4294967295,0])
            raw=call.replace('root: rows.as_slice().take(0)','root: root.as_slice()').replace('frames.as_slice()','frames.as_slice().take(0)').replace('rows: rows.as_slice()','rows: rows.as_slice().take(0)')
            body+=[f'if {raw}!=1: return false']
            for bad in [raw.replace('root.as_slice()','root.as_slice().take(9)'), raw.replace('root.as_slice()','root.as_slice().take(11)'),
                        call.replace('scopes.as_mut_slice()','scopes.as_mut_slice().take_mut(7)'),call.replace('types.as_slice()','types.as_slice().take(2)'),
                        call.replace('bindings.as_mut_slice()','bindings.as_mut_slice().take_mut(7)'),call.replace('frames.as_slice()','frames.as_slice().take(1)'),
                        call.replace('component: 1','component: CL_NONE'),call.replace('name: 0','name: CL_NONE')]:
                body.append(f'if {bad}!=CL_NONE: return false')
            for key,value,restore in [('frames[1]',4,8),('frames[1]',9,8),('frames[0]',3,0),('rows[3]',2,0),('types[0]',4294967295,1)]:
                body.extend([f'{key}={value}',f'if {call}!=CL_NONE: return false',f'{key}={restore}'])
        return body+[f'return {call}=={want}']
    if tag=='declared':
        old,names,records,faces,past,current,reused=data
        n=len(records)//3
        body=array('records',records)+array('faces',faces)
        body+=[f'let names={byte_string(names)}',f'let past={byte_string(past)}',f'let current={byte_string(current)}',
               f'var folded: FixedArray[u8,{max(len(names),1)}]=fixed_new()',
               f'var table: FixedArray[u32,{max(16*n,1)}]=fixed_new()',
               f'var slots: FixedArray[u64,{max(12*n,1)}]=fixed_new()']
        call=f'cl_theme_declared_changed(old: {old},names:,rows: records.as_slice().take({len(records)}),faces: faces.as_slice().take({len(faces)}),past:,current:,edit folded: folded.as_mut_slice(),edit table: table.as_mut_slice(),edit slots: slots.as_mut_slice())'
        if reused and n:
            for token in ('folded','slots','table'):
                bad=call.replace(token+'.as_mut_slice()',token+'.as_mut_slice().take_mut(0)')
                body.append(f'if {bad}!=CL_NONE: return false')
            for index in (0,2,3,5):
                value='CL_NONE' if index<3 else '0'
                body+=[f'records[{index}]={value}',f'if {call}!=CL_NONE: return false',f'records[{index}]={records[index]}']
            # Leave one valid byte or face outside the last stack.
            for index in (len(records)-3,len(records)-1):
                end=records[index]
                body+=[f'records[{index}]={end-1}',f'if {call}!=CL_NONE: return false',f'records[{index}]={end}']
            body+=['faces[0]=131072',f'if {call}!=CL_NONE: return false',f'faces[0]={faces[0]}']
            for bad in (call.replace(f'old: {old}',f'old: {n+1}'),call.replace('records.as_slice().take(18)','records.as_slice().take(17)'),call.replace('names:,','names: names.take(names.len-1),')):
                assert call!=bad
                body.append(f'if {bad}!=CL_NONE: return false')
        return body+[f'return {call}=={int(not reused)}']
    if tag=='font_frame':
        children,attrs,frame,within,positions,names,actions=data
        ends=[len(''.join(attrs[:i+1]).encode()) for i in range(len(attrs))]
        pool=literal(''.join(attrs))
        body=array('ends',ends)+['var selected: FixedArray[u32,8]=fixed_new()', 'var info: FixedArray[u32,3]=fixed_new()']
        call=f'cl_theme_scan_fonts(known: {boolean(frame is not None)},children: {boolean(children)},declared: 17,names: {pool},ends: ends.as_slice().take({len(attrs)}),edit selected: selected.as_mut_slice(),edit info: info.as_mut_slice())'
        bad=[call.replace('declared: 17','declared: CL_NONE'),call.replace('info.as_mut_slice()', 'info.as_mut_slice().take_mut(2)')]
        if frame is not None and attrs:
            bad.append(call.replace(f'take({len(attrs)})','take(0)'))
            body+=['ends[0]=CL_NONE',f'if {call}!=0xffffffffffffffff: return false',f'ends[0]={ends[0]}']
        if positions:
            bad.append(call.replace('selected.as_mut_slice()', 'selected.as_mut_slice().take_mut(0)'))
        body+=[f'if {b}!=0xffffffffffffffff: return false' for b in bad]
        result=((int(frame is not None)+int(within))<<32)+len(positions)
        body.append(f'if {call}!={result}: return false')
        if frame is not None: body.append(f'if info[0]!=0 or info[1]!={int(frame)} or info[2]!=17: return false')
        body+=[f'if selected[{i}]!={j}: return false' for i,j in enumerate(positions)]
        body+=[f'if cl_theme_scan_font_row(name: {literal(n)},available: {boolean(frame is not None)})!={v}: return false' for n,v in zip(names,actions)]
        return body+['return cl_theme_scan_font_row(name: b"\\xff",available: false)==CL_NONE']
    if tag=='role_rows':
        mode,words,expected=data
        pool=''.join(words)
        ends=[len(''.join(words[:i+1]).encode()) for i in range(len(words))]
        body=array('ends',ends)+['var selected: FixedArray[u32,32]=fixed_new()', 'var dst: FixedArray[u8,512]=fixed_new()']
        call=f'cl_theme_role_rows(mode: {mode},pool: {literal(pool)},ends: ends.as_slice(),edit selected: selected.as_mut_slice(),edit dst: dst.as_mut_slice())'
        for bad in (call.replace('dst.as_mut_slice()', 'dst.as_mut_slice().take_mut(0)'),call.replace('selected.as_mut_slice()', 'selected.as_mut_slice().take_mut(1)'),call.replace('ends.as_slice()', 'ends.as_slice().take(1)'),call.replace(f'mode: {mode}','mode: 3')):
            body.append(f'if {bad}!=CL_NONE: return false')
        body+=[f'ends[1]=0',f'if {call}!=CL_NONE: return false',f'ends[1]={ends[1]}',
               'ends[0]=CL_NONE',f'if {call}!=CL_NONE: return false',f'ends[0]={ends[0]}']
        body.append(f'if {call}!={len(expected)}: return false')
        text=''
        for i,(span,name) in enumerate(expected):
            text+=name
            body.append(f'if selected[{2*i}]!={span} or selected[{2*i+1}]!={len(text.encode())}: return false')
        return body+[f'return dst.as_slice().eq_at(0,{literal(text)})']
    if tag=='document':
        rows,cells,ranges,kinds,edges,text,app,theme,packages,tokens=data
        body=array('rows',rows)+array('ranges',ranges)+array('edges',edges)
        body+=[f'var cells: FixedArray[u64,{len(cells)}]=fixed_new()']
        body+=[f'cells[{i}]={v}' for i,v in enumerate(cells) if v]
        size=4+2*len(packages)+4*len(tokens)
        css=''.join(v for _,_,v in tokens).encode()
        body+=[f'var dst: FixedArray[u32,{size}]=fixed_new()','var css: FixedArray[u8,256]=fixed_new()']
        call=f'cl_theme_document(generation: 17,rows: rows.as_slice(),cells: cells.as_slice(),ranges: ranges.as_slice(),kinds: {byte_string(bytes(kinds))},edges: edges.as_slice().take({len(edges)}),text: {byte_string(bytes(text))},edit dest: dst.as_mut_slice(),edit css: css.as_mut_slice())'
        if app is None and not theme:
            for bad in (call.replace('generation: 17','generation: 0'),call.replace('generation: 17','generation: CL_NONE'),call.replace('dst.as_mut_slice()', 'dst.as_mut_slice().take_mut(3)'),call.replace('rows.as_slice()', 'rows.as_slice().take(0)')):
                body.append('if '+bad+'!=CL_NONE: return false')
            body += [f'cells[{len(cells)-10}]=4294967295','if '+call+'!=CL_NONE: return false',
                     f'cells[{len(cells)-10}]={cells[-10]}']
        if packages or tokens:
            body.append('if '+call.replace('dst.as_mut_slice()',f'dst.as_mut_slice().take_mut({size-1})')+'!=CL_NONE: return false')
        if tokens:
            body.append('if '+call.replace('css.as_mut_slice()','css.as_mut_slice().take_mut(0)')+'!=CL_NONE: return false')
        body.append('if '+call+f'!={len(tokens)}: return false')
        header=[cells[-13],cells[-14],app if app is not None else 4294967295,len(packages)]
        assert theme==(header[1]!=4294967295)
        for source,lib in packages: header.extend([source,int(lib)])
        n=0
        for line,name,value in tokens:
            start=n
            n+=len(value.encode())
            body.append(f'let name{line}=dst[{len(header)+1}]')
            body.append(f'if name{line}>=ranges.as_slice().len/2: return false')
            body.append(f'if ranges[2*name{line}+1]-ranges[2*name{line}]!={len(name.encode())} or not {byte_string(bytes(text))}.eq_at(ranges[2*name{line}],{literal(name)}): return false')
            header.extend([line,None,start,n])
        return body+[f'if dst[{i}]!={v}: return false' for i,v in enumerate(header) if v is not None]+[f'return css.as_slice().eq_at(0,{byte_string(css)})']
    if tag=='walk':
        cells,all_ids,elements=data
        checks=array('cells',cells)+['var dst: FixedArray[u32,32]=fixed_new()']
        for flag,out in [(False,all_ids),(True,elements)]:
            checks+=[f'if cl_theme_view_walk(generation: 17,data: cells.as_slice(),elements: {boolean(flag)},edit dst: dst.as_mut_slice())!={len(out)}: return false']
            checks+=[f'if dst[{i}]!={v}: return false' for i,v in enumerate(out)]
        return checks+['return true']
    if tag=='classrows':
        names,own,want=data
        return array('names',names)+array('own',own)+[
            'var dst: FixedArray[u32,5]=fixed_new()','var raw: FixedArray[u32,5]=fixed_new()',
            'var projection: FixedArray[u32,20]=fixed_new()','var kept: FixedArray[u32,5]=fixed_new()',
            f'if cl_theme_class_rows(generation: 1,names: names.as_slice(),own: own.as_slice(),edit raw: raw.as_mut_slice(),edit projection: projection.as_mut_slice(),edit kept: kept.as_mut_slice(),edit dst: dst.as_mut_slice())!={len(want)}: return false']+[f'if dst[{i}]!={v}: return false' for i,v in enumerate(want)]+['return true']
    if tag=='lint':
        meta,css,selected,want=data
        body=array('meta',meta)+array('css',css)+['var rows: FixedArray[u32,16]=fixed_new()', 'var distinct: FixedArray[u32,32]=fixed_new()',
          f'if cl_theme_lint_measures(generation: 4294967300,data: meta.as_slice(),css: css.as_slice().take({len(css)}),edit selected: rows.as_mut_slice(),edit distinct: distinct.as_mut_slice())!={len(selected)//2}: return false']
        return body+[f'if rows[{i}]!={v}: return false' for i,v in enumerate(selected)]+[f'if distinct[{i}]!={v}: return false' for i,v in enumerate(want)]+['return true']
    if tag=='leaves':
        nodes,want=data
        checks=array('nodes',nodes)+['var work: FixedArray[u32,128]=fixed_new()','var dst: FixedArray[u32,16]=fixed_new()',
            f'if cl_theme_leaves(nodes: nodes.as_slice(), root: {len(nodes)//4-1}, edit work: work.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut({len(want)}))!={len(want)}: return false']
        return checks+[f'if dst[{i}]!={v}: return false' for i,v in enumerate(want)]+['return true']
    if tag=='kind':
        kind,value=data
        return [f'return cl_theme_kernel_kind({kind})=={value if value is not None else "CL_NONE"}']
    if tag=='number':
        kinds,has=data
        return [f'return cl_theme_number_tokens({byte_string(kinds)})=={boolean(has)}']
    if tag=='measure':
        names,text,value=data
        return [f'return cl_theme_measure_written(data: {byte_string(b"".join(map(packed,names)))}, text: {literal(text)})=={value if value is not None else "CL_NONE"}']
    if tag=='profile':
        values,has=data
        return [f'return cl_theme_stand_in_profiles({byte_string(b"".join(map(packed,values)))})=={int(has)}']
    if tag=='reference':
        context,own,shared,wrong=data
        return [f'return cl_theme_packages_references(context: {context}, own: {boolean(own)}, icon: false, shared: {boolean(shared)}, sibling: false, named: false, read_name: false, literal: false, overridden: false)=={boolean(wrong)}']
    if tag=='ns':
        name,ns=data
        return [f'return cl_theme_packages_namespace({literal(name)})=={len(name.encode())-len(ns.encode())}']
    if tag=='span':
        line,at=data
        checks=array('sources',[7,9])+['var buf: FixedArray[u32,5]=fixed_new()',
            f'if cl_theme_packages_span(sources: sources.as_slice(), line: {line}, col: 42, edit span: buf.as_mut_slice())!={int(at is not None)}: return false']
        return checks+[f'if buf[{i}]!={v}: return false' for i,v in enumerate(at or [])]+['return true']
    if tag=='base':
        name,is_base=data
        return [f'return cl_theme_packages_base({literal(name)})=={boolean(is_base)}']
    if tag=='merge':
        package,title,lines,own,names,errors,selected=data
        app=byte_string(bytes([4])+packed('pkg.ink') if own else b'')
        encoded=byte_string(b''.join(bytes([t])+packed(n) for t,n,_ in names))
        checks=[f'var d: FixedArray[u8,{len(names)+1}]=fixed_new()',
            f'if cl_theme_packages_merge(band: 0, lines: {lines}, package: {literal(package)}, title: {literal(title)}, app: {app}, names: {encoded}, edit decisions: d.as_mut_slice())!={int(bool(errors))}: return false']
        checks.append(f'if d[0]!={2 if any(line==1 for _,line in errors) else 0}: return false')
        selected_lines={line-268435456 for _,line in selected}
        for i,(_,name,line) in enumerate(names):
            refusal=next((id for id,l in errors if l==line),None)
            if not refusal and errors: continue
            action={'forma-package-name':3,'forma-package-block':2,None:int(line not in selected_lines)}[refusal]
            checks.append(f'if d[{i+1}]!={action}: return false')
        if not errors:
            coords=[x for _,_,line in names for x in (line,line)]
            checks+=array('coords',coords)+array('bounds',[2*(i+1) for i in range(len(names))])
            checks+=[f'if cl_theme_package_rows(band: 0,decisions: d.as_slice().tail(1),ends: bounds.as_slice().take({len(names)}),edit lines: coords.as_mut_slice().take_mut({len(coords)}))!={len(selected)}: return false']
            for i,(_,name,line) in enumerate(names):
                answer=next((n for t,n in selected if t==name),4294967295)
                checks.append(f'if coords[{2*i}]!={answer}: return false')
                if answer!=4294967295: checks.append(f'if coords[{2*i+1}]!={answer}: return false')
        return checks+['return true']
    if tag=='selected':
        ids,strict,want=data
        checks=array('ids',ids)+['var slots: FixedArray[u32,2]=fixed_new()', 'var chosen: FixedArray[u32,2]=fixed_new()',
           f'if cl_theme_scan_bind(ids: ids.as_slice(), strict: {byte_string(strict)}, edit slots: slots.as_mut_slice(), edit chosen: chosen.as_mut_slice())!={len(want)}: return false']
        return checks+[f'if chosen[{i}]!={v}: return false' for i,v in enumerate(want)]+['return true']
    if tag=='expr':
        text,hits,ranges=data
        if ranges is None:
            return array('hits',hits)+['var buf: FixedArray[u32,32]=fixed_new()',
                f'return cl_theme_scan_expressions(text: {literal(text)}, hits: hits.as_slice(), edit ranges: buf.as_mut_slice())==CL_NONE-1']
        checks=array('hits',hits)+['var buf: FixedArray[u32,32]=fixed_new()',
            f'if cl_theme_scan_expressions(text: {literal(text)}, hits: hits.as_slice().take({len(hits)}), edit ranges: buf.as_mut_slice().take_mut({2*len(ranges)}))!={len(ranges)}: return false']
        return checks+[f'if buf[{2*i}]!={p} or buf[{2*i+1}]!={n}: return false' for i,(p,n) in enumerate(ranges)]+['return true']
    if tag=='words':
        text,pairs,dotted=data
        code=['var buf: FixedArray[u32,256]=fixed_new()',
              f'if cl_theme_scan_dotted_name({literal(text)})!={boolean(dotted)}: return false',
              f'if cl_theme_scan_words(text: {literal(text)}, edit ranges: buf.as_mut_slice().take_mut({2*len(pairs)}))!={len(pairs)}: return false']
        for i,(p,n) in enumerate(pairs):
            code.append(f'if buf[{2*i}]!={p} or buf[{2*i+1}]!={n}: return false')
        return code+['return true']
    if tag=='condition':
        clauses,hit,message,mention=data
        flat=[]; ends=[]
        for pairs in clauses:
            flat+=pairs
            ends.append(len(flat))
        result=(hit<<32)|len(message.encode())
        return array('pairs',flat)+array('ends',ends)+array('base',[0,1])+[
            'var buf: FixedArray[u8,256]=fixed_new()',
            f'if cl_theme_profile_error(mention: false, name: b"ink", defaults: base.as_slice(), conditions: pairs.as_slice().take({len(flat)}), ends: ends.as_slice().take({len(ends)}), edit dst: buf.as_mut_slice())!=0x{result:016x}: return false',
            f'if not buf.as_slice().eq_at(0,{literal(message)}): return false',
            f'if cl_theme_profile_error(mention: true, name: b"x", defaults: base.as_slice().take(0), conditions: pairs.as_slice().take(0), ends: ends.as_slice().take(0), edit dst: buf.as_mut_slice())!={len(mention.encode())}: return false',
            f'return buf.as_slice().eq_at(0,{literal(mention)})']
    if tag=='mentions':
        names,values,active,rejected=data
        ends=[]
        limits=[]
        pool=b''
        for word in names:
            pool+=word.encode()
            ends.append(len(pool))
        for group in values:
            for val in group:
                pool+=val.encode()
                ends.append(len(pool))
            limits.append(len(ends))
        checks=array('ends',ends)+array('limits',limits)+array('selected',active)
        checks+=['var bins: FixedArray[u32,128]=fixed_new()','var words: FixedArray[u32,128]=fixed_new()','var rejected: FixedArray[u32,16]=fixed_new()',
            f'if cl_theme_profile_mentions(pool: {byte_string(pool)}, ends: ends.as_slice(), limits: limits.as_slice(), active: selected.as_slice().take({len(active)}), edit table: bins.as_mut_slice(), edit words: words.as_mut_slice(), edit rejected: rejected.as_mut_slice())!={len(rejected)}: return false']
        return checks+[f'if rejected[{i}]!={v}: return false' for i,v in enumerate(rejected)]+['return true']
    if tag=='pkgerr':
        kind,pkg,name,ident,message=data
        code={'forma-package-block':1,'forma-package-name':2}[ident]
        size=len(message.encode())
        args=f'kind: {kind}, package: {literal(pkg)}, name: {literal(name)}, edit dst: dst.as_mut_slice()'
        return ['var dst: FixedArray[u8,512]=fixed_new()',
            f'if cl_theme_package_diagnostic({args}.take_mut({size-1}))!=0xffffffffffffffff: return false',
            f'if cl_theme_package_diagnostic({args}.take_mut({size}))!=0x{code:08x}{size:08x}: return false',
            f'return dst.as_slice().eq_at(0,{literal(message)})']
    if tag=='origin':
        tag,payload,line,fields=data
        source=fields[0]
        code=0 if source==0 else 2 if source==31 else 3 if source in (11,12) else 1
        want=fields if code==1 else [source-11] if code==3 else [0] if code==2 else []
        body=array('sources',[15,16])+['var span: FixedArray[u32,5]=fixed_new()',
            f'if cl_theme_token_span(sources: sources.as_slice(), params: 1, tag: {tag}, payload: {payload}, line: {line}, col: 21, edit span: span.as_mut_slice())!={code}: return false']+[f'if span[{i}]!={v}: return false' for i,v in enumerate(want)]
        body+=array('defaults',[0,31,7,2,8,0])+array('lines',[0,11,1,2,4,0,1,12,2,5,9,1])
        n=payload*6 if tag else 0
        args=f'sources: sources.as_slice(), defaults: defaults.as_slice(), lines: lines.as_slice().take({n}), tag: {tag}, payload: {payload}, line: {line}, col: 21, edit dst: span.as_mut_slice()'
        ordinal=want[0] if code in (2,3) else 4294967295
        body+=[f'if cl_theme_location({args}.take_mut(4))!=0xffffffffffffffff: return false',
               f'if cl_theme_location({args})!=0x{code:08x}{ordinal:08x}: return false']
        if tag==0 and source==9:
            raw=args.replace('payload: 9','payload: CL_NONE')
            body+=[f'if cl_theme_location({raw})!=0x1ffffffff or span[0]!=CL_NONE: return false',
                   f'if cl_theme_location({args})!=0x1ffffffff: return false']
        return body+[f'if span[{i}]!={v}: return false' for i,v in enumerate(fields+[ordinal])]+['return true']
    if tag in ('keys','read'):
        if tag=='keys':
            entries,ids,first=data
            values=[s for s,_ in entries]
        else:
            names,lines,words,chosen=data
            values=names+[s for s,_ in lines]
        ends=[]
        pool=b''
        for s in values:
            pool+=s.encode()
            ends.append(len(pool))
        checks=array('ends',ends)+[f'let pool={byte_string(pool)}']
        if tag=='keys':
            checks+=['var bins: FixedArray[u32,64]=fixed_new()','var ids: FixedArray[u32,16]=fixed_new()','var first: FixedArray[u32,16]=fixed_new()',
                f'if cl_theme_keys(pool:, ends: ends.as_slice().take({len(ends)}), modes: {byte_string([m for _,m in entries])}, edit table: bins.as_mut_slice(), edit keys: ids.as_mut_slice(), edit first: first.as_mut_slice())!={len(first)}: return false']
            for i,key in enumerate(ids): checks.append(f'if ids[{i}]!={key}: return false')
            for i,value in enumerate(first): checks.append(f'if first[{i}]!={value}: return false')
        else:
            first=[int(pair not in lines[:j]) for j,pair in enumerate(lines)]
            data=b'';limits=[]
            for text,_ in lines:
                data+=text.encode()
                limits.append(len(data))
            checks+=array('limits',limits)+['var idx: FixedArray[u64,32]=fixed_new()', 'var mask: FixedArray[u8,8]=fixed_new()', 'var owner_table: FixedArray[u32,64]=fixed_new()',
                f'if cl_theme_literal_owners(generation: 4294967300,pool: {byte_string(data)},ends: limits.as_slice().take({len(lines)}),strict: {byte_string([int(b) for _,b in lines])},edit table: owner_table.as_mut_slice(),edit index: idx.as_mut_slice(),edit keep: mask.as_mut_slice())!={sum(first)}: return false']
            checks += [f'if mask[{i}]!={flag}: return false' for i,flag in enumerate(first)]
            checks+=['var bins: FixedArray[u32,256]=fixed_new()']
            checks+=[f'var {x}: FixedArray[u32,128]=fixed_new()' for x in ('hits','ranges','words','rows','ids','slots','chosen')]
            checks+=['var priority: FixedArray[u8,64]=fixed_new()',
                f'let bits=cl_theme_scan_read(pool:, ends: ends.as_slice().take({len(ends)}), strict: {byte_string([int(b) for _,b in lines])}, edit table: bins.as_mut_slice(), edit hits: hits.as_mut_slice(), edit ranges: ranges.as_mut_slice(), edit words: words.as_mut_slice(), edit rows: rows.as_mut_slice(), edit ids: ids.as_mut_slice(), edit priority: priority.as_mut_slice(), edit slots: slots.as_mut_slice(), edit chosen: chosen.as_mut_slice())',
                f'if bits!=0x{len(words):08x}{len(chosen):08x}: return false']
            for i,w in enumerate(words):
                checks.append(f'if words[{2*i+1}]!={len(w.encode())} or not pool.eq_at(words[{2*i}],{literal(w)}): return false')
            for i,(text,line,strict) in enumerate(chosen):
                checks+=[f'let p{i}=3*chosen[{i}]',
                    f'if rows[p{i}+2]!={line} or priority[chosen[{i}]]!={int(strict)}: return false',
                    f'if rows[p{i}+1]!={len(text.encode())} or not pool.eq_at(rows[p{i}],{literal(text)}): return false']
        return checks+['return true']
    if tag=='role':
        name,role=data
        expected=(role[0]<<32 | len(role[1].encode())) if role else 0xffffffff00000000
        return ['var buf: FixedArray[u8,256]=fixed_new()',
            f'let word=cl_theme_role_named(name: {literal(name)}, edit dst: buf.as_mut_slice())',
            f'return word==0x{expected:016x} and buf.as_slice().eq_at(0,{literal(role[1] if role else "")})']
    if tag=='admit':
        name,host,role,answer=data
        index=role if role is not None else 'CL_NONE'
        code={'lower-theme-name':1,'lower-theme-tint':2}[answer[0]] if answer else 0
        msg=answer[1] if answer else ""
        return ['var buf: FixedArray[u8,256]=fixed_new()',
            f'let word=cl_theme_admitted(name: {literal(name)}, host: {literal(host)}, role: {index}, edit dst: buf.as_mut_slice())',
            f'return word==0x{(code<<32 | len(msg.encode())):016x} and buf.as_slice().eq_at(0,{literal(msg)})']
    if tag=='mode':
        args,axes,error=data
        buf=b''.join(packed(name)+le(len(values))+b''.join(map(packed,values)) for name,values in axes)
        axis,val=(args+[None,None])[:2]
        return ['var seen: FixedArray[u8,4]=fixed_new()','var buf: FixedArray[u8,256]=fixed_new()',
                f'let n=cl_theme_set_mode_args(arity: {len(args)}, literal_axis: {boolean(axis is not None)}, literal_value: {boolean(val is not None)}, axis: {literal(axis or "")}, value: {literal(val or "")}, axes: {byte_string(buf)}, edit seen: seen.as_mut_slice(), edit dst: buf.as_mut_slice())',
                f'return n=={len((error or "").encode())} and buf.as_slice().eq_at(0,{literal(error or "")})']
    if tag=='literals':
        nodes,strings,numbers,leaves,all_values=data
        flags=int(strings)+2*int(numbers)
        checks=array('nodes',nodes)+['var work: FixedArray[u32,32]=fixed_new()','var dst: FixedArray[u32,32]=fixed_new()']
        for templates,indices in [(False,leaves),(True,all_values)]:
            checks.append(f'if cl_theme_scan_literals(nodes: nodes.as_slice(), root: {len(nodes)//4-1}, templates: {boolean(templates)}, edit stack: work.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut({len(indices)}))!=0x{flags:08x}{len(indices):08x}: return false')
            checks.extend(f'if dst[{i}]!={v}: return false' for i,v in enumerate(indices))
        return checks+['return true']
    if tag=='pins':
        text,axes,error=data
        buf=b''.join(packed(name)+le(len(values))+b''.join(map(packed,values)) for name,values in axes)
        return ['var seen: FixedArray[u8,4]=fixed_new()','var buf: FixedArray[u8,256]=fixed_new()',
                f'let n=cl_theme_check_pins(text: {literal(text)}, axes: {byte_string(buf)}, edit seen: seen.as_mut_slice(), edit dst: buf.as_mut_slice())',
                f'return n=={len((error or "").encode())} and buf.as_slice().eq_at(0,{literal(error or "")})']
    if tag=='carry':
        change,reused=data
        old=[0,0,1,0]
        live=old.copy()
        if change in range(1,5): live[change-1]^=1
        return array('offer',[0,0,0,1,1])+array('old',old)+array('live',live)+[
            'var slots: FixedArray[u64,4]=fixed_new()',
            'var capture: FixedArray[u32,6]=fixed_new()', 'var published: FixedArray[u32,3]=fixed_new()',
            f'if cl_theme_retained_inputs(generation: 99,file: 42,stop: false,offer: offer.as_slice(),prior: b"",current: b"",old: old.as_slice(),live: live.as_slice().take({0 if change==5 else 4}),edit slots: slots.as_mut_slice(),edit capture: capture.as_mut_slice())!={11 if reused else 13}: return false',
            f'if cl_theme_commit_scan(generation: 99,stop: false,request: {11 if reused else 13},bound: 7,offer: offer.as_slice(),intent: capture.as_slice(),edit published: published.as_mut_slice())!=7: return false',
            'if published[0]!=capture[0] or published[1]!=capture[1] or published[2]!=capture[2]: return false',
            f'return capture[0]=={1 if reused else 2}']
    if tag=='retain':
        keep,offer,stop,calls,stored,publish=data
        old=[int(offer==k) for k in (2,3,4)]+[40,41]
        expected=calls+(8 if publish else 0)+(2*stored if keep else 0)
        return array('old',old)+[
            f'let choice=cl_theme_retained_scan(keep: {boolean(keep)}, stop: {boolean(stop)}, declared: 0, views: 0, carried: 0, offer: old.as_slice().take({5 if offer else 0}))',
            f'if choice!={expected}: return false']+(['return true'] if not keep else [
            'var capture: FixedArray[u32,6]=fixed_new()', 'var published: FixedArray[u32,3]=fixed_new()',
            f'if cl_theme_retained_job(stop: {boolean(stop)}, offer: old.as_slice().take({5 if offer else 0}), prior: b"x", current: b"x", edit capture: capture.as_mut_slice())!={expected}: return false',
            'var owner_slots: FixedArray[u64,4]=fixed_new()',
            'var carried: FixedArray[u32,4]=fixed_new()',
            f'if cl_theme_retained_inputs(generation: 5,file: CL_NONE,stop: {boolean(stop)},offer: old.as_slice().take({5 if offer else 0}),prior: b"x",current: b"x",old: carried.as_slice().take(0),live: carried.as_slice().take({4 if offer==4 else 0}),edit slots: owner_slots.as_mut_slice(),edit capture: capture.as_mut_slice())!={expected}: return false',
            f'if cl_theme_commit_scan(generation: 5,stop: {boolean(stop)},request: choice,bound: 42,offer: old.as_slice().take({5 if offer else 0}),intent: capture.as_slice(),edit published: published.as_mut_slice())!=42: return false',
            'if published[0]!=capture[0] or published[1]!=capture[1] or published[2]!=capture[2]: return false',
            f'return capture[0]=={40 if stored==1 else 2} and capture[1]=={(41 if stored==1 else 2) if publish else 0} and capture[2]=={(40 if stored==1 else 2) if publish else 0}'])
    if tag=='scheme':
        app,keys,rows,values,names,css,want=data
        n=len(names)
        checks=array('data',rows)+[f'var values: FixedArray[u64,{len(values)}]=fixed_new()']
        checks += [f'values[{i}]=0x{v:016x}' for i,v in enumerate(values)]
        checks += [f'var scratch: FixedArray[u32,{2*keys+3*n}]=fixed_new()',
                   f'var result: FixedArray[u32,{3*n}]=fixed_new()',
                   f'if cl_theme_one_scheme_tokens(app: {app}, keys: {keys}, rows: data.as_slice(), values: values.as_slice(), edit scratch: scratch.as_mut_slice(), edit result: result.as_mut_slice())!={len(want)}: return false']
        for j,(name,value,every) in enumerate(want):
            i=names.index(name)
            start=rows[8*i-1] if i else 0
            v=css.index(value,start,rows[8*i+7])
            checks.append(f'if result[{3*j}]!={i} or result[{3*j+1}]!={v} or result[{3*j+2}]!={int(every)}: return false')
        texts=names+css
        checks+=array('spellings',[texts.index(v) for v in texts])
        checks+=[f'if cl_theme_scheme_job(generation: 1,app: {app},keys: {keys},rows: data.as_slice(),values: values.as_slice(),spelling: spellings.as_slice(),edit scratch: scratch.as_mut_slice(),edit result: result.as_mut_slice())!={len(want)}: return false']
        for j,(name,value,every) in enumerate(want):
            checks.append(f'if result[{3*j}]!={texts.index(name)} or result[{3*j+1}]!={texts.index(value)} or result[{3*j+2}]!={int(every)}: return false')
        return checks+['return true']
    if tag=='bind':
        ids,flags,replacement,role,code,values,unique=data
        n=len(ids)
        checks=array('ids',ids)+['var values: FixedArray[u32,16]=fixed_new()',
            f'if cl_theme_bind(css: ids.as_slice().take({n}), inherited: {byte_string(flags)}, profile: {replacement}, role: {boolean(role)}, edit values: values.as_mut_slice())!={code}: return false']
        if code&4:
            checks += [f'if values[{i}]!={v}: return false' for i,v in enumerate(values)]
            size=n if code&16 else 0
            checks+=array('data',[41,42 if role else 4294967295,values[0],2,int(bool(code&8)),size])
            checks+=['var tmp: FixedArray[u32,17]=fixed_new()', 'var result: FixedArray[u32,3]=fixed_new()', 'var distinct: FixedArray[u32,16]=fixed_new()',
            f'if cl_theme_entry_index(generation: 42,data: data.as_slice(),tuples: values.as_slice().take({size}),edit output: result.as_mut_slice(),edit distinct: distinct.as_mut_slice(),edit scratch: tmp.as_mut_slice())!={len(unique)}: return false',
            f'if result[0]!={int(not(code&8))} or result[1]!={values[0]} or result[2]!={len(unique)}: return false']
            checks+=[f'if distinct[{i}]!={v}: return false' for i,v in enumerate(unique)]
        if unique:
            checks += ['var measures: Arena[ClMeasure]=arena_new(0)','var texts: Arena[u32]=arena_new(0)',
                f'if cl_measures_add(edit rows: measures,edit values: texts,generation: 1,name: 41,kind: 2,inherited: false,css: values.as_slice().take({n}))!=0: return false',
                f'if measures.at(0).count!={len(unique)}: return false']
            checks += [f'if texts.at({i})!={v}: return false' for i,v in enumerate(unique)]
        return checks+['return true']
    if tag=='profiles':
        keys,rows,packet,pairs=data
        checks=array('rows',rows)+['var work: FixedArray[u32,128]=fixed_new()','var result: FixedArray[u32,64]=fixed_new()',
            f'if cl_theme_profiles(keys: {keys}, rows: rows.as_slice(), text: {byte_string(packet)}, edit work: work.as_mut_slice(), edit result: result.as_mut_slice())!={len(pairs)}: return false']
        return checks+[f'if result[{2*i}]!={a} or result[{2*i+1}]!={b}: return false' for i,(a,b) in enumerate(pairs)]+['return true']
    if tag=='fold':
        strict,lines,said,ok,kept=data
        answer=(len(said)<<32)+(len(kept) if ok else 0xffffffff)
        checks=array('lines',lines)+[f'var said: FixedArray[u32,{len(lines)}]=fixed_new()',
            f'var kept: FixedArray[u32,{len(strict)}]=fixed_new()',
            f'let got=cl_theme_fold(strict: {byte_string(strict)}, lines: lines.as_slice(), edit said: said.as_mut_slice(), edit kept: kept.as_mut_slice())',
            f'if got!=0x{answer:016x}: return false']
        checks += [f'if lines[said[{i}]]!={v}: return false' for i,v in enumerate(said)]
        checks += [f'if kept[{i}]!={v}: return false' for i,v in enumerate(kept)]
        return checks+['return true']
    raise ValueError(case)
