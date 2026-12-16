from pathlib import Path
import struct,collections,json

def lit(data):
    return 'b"'+''.join('\\x%02x'%b for b in data)+'"'

def items(data):
    while data:
        n=struct.unpack_from('<I',data)[0]
        assert len(data)>=4+n
        yield data[4:4+n]
        data=data[4+n:]

def tests(two,only=None):
    counts=collections.Counter()
    rows=Path('oracle/vectors.tsv').read_text().splitlines()
    rows+=Path('oracle/turn.tsv').read_text().splitlines()
    for i,row in enumerate(rows):
        kind,tag,data,status,answer=row.split('\t')
        if only and kind not in only: continue
        counts[kind]+=1
        tag=int(tag)
        raw=bytes.fromhex(data)
        a=list(items(raw))
        expected=bytes.fromhex(answer)
        head=f'pub fn test_web_expressions_{kind}_{i}() -> bool:\n\tfacets fuel\n'
        if kind=='outer':
            regions=list(map(int,a))
            edges=json.loads(expected)
            body=head+f'\tvar r: FixedArray[u32,{len(regions)}]=fixed_new()\n\tvar edges: FixedArray[u32,{max(2,len(edges))}]=fixed_new()\n'
            body+=''.join(f'\tr[{j}]={v}\n' for j,v in enumerate(regions))
            body+=f'\tlet n=web_expr_outer_reads(regions: r.as_slice(), shift: {tag%256}, depth: {(tag>>8)%256}, flat: {str(bool(tag>>16)).lower()}, edit edges: edges.as_mut_slice())\n'
            yield body+f'\treturn n=={len(edges)//2}'+''.join(f' and edges[{j}]=={v}' for j,v in enumerate(edges))+'\n'
            continue
        if kind=='reads':
            yield head+f'\treturn web_dataset_reads({lit(bytes.fromhex(a[0].decode()))})=={int(expected)}\n'
            continue
        if kind=='invalid_policy':
            yield head+f'\tvar dst: FixedArray[u8,256]=fixed_new()\n\treturn web_expr_policy(op: {tag%256}, id: {tag>>8}, checked: false, edit dst: dst.as_mut_slice())==-3\n'
            continue
        if kind=='insert':
            args=', '.join(f'{name}: {lit(v)}' for name,v in zip(['script','head','helpers','encoder'],a))
            n=len(expected) if status=='0' else {b'boundary':-2,b'short':-3}[expected]
            body=head+f'\tvar dst: FixedArray[u8,{max(64,n)}]=fixed_new()\n\treturn web_expr_script({args}, edit dst: dst.as_mut_slice())=={n}'
            yield body+(f' and dst.as_slice().eq_at(0,{lit(expected)})' if n>=0 else '')+'\n'
            continue
        if kind=='merge':
            yield head+f'\treturn web_expressions_test_merge(yes: {lit(a[1])}, no: {lit(a[2])}, tag: {tag}, expected: {lit(expected)})\n'
            continue
        if kind=='arguments':
            yield head+f'\tvar meta: FixedArray[u32,1]=fixed_new()\n\tvar dst: FixedArray[u8,{len(expected)}]=fixed_new()\n\tlet n=web_expr_arguments(event: false, count: {len(a)//3}, body: {lit(a[0])}, args: {lit(raw[len(a[0])+4:])}, edit meta: meta.as_mut_slice(), edit dst: dst.as_mut_slice())\n\treturn n=={len(expected)} and dst.as_slice().eq_at(0,{lit(expected)})\n'
            continue
        if kind=='constant':
            failure=0 if status=='0' else -9 if expected==b'live' else -8 if b'reserved' in expected else -5
            yield head+f'\treturn web_expressions_test_constant(native: {str(bool(tag)).lower()}, s: {lit(a[0])}, expected: {lit(expected)}, failure: {failure})\n'
            continue
        if kind=='runtime':
            yield head+f'\treturn web_expressions_test_runtime(runtime: {lit(a[0])}, resources: {tag%4}, gated: {str(bool(tag&4)).lower()}, reads: {str(bool(tag&8)).lower()}, expected: {lit(expected)}, error: {str(status=="1").lower()})\n'
            continue
        if kind=='dataset':
            yield head+f'\treturn web_expressions_test_dataset(native: {str(bool(tag)).lower()}, data: {lit(raw)}, expected: {lit(expected)}, error: {str(status=="1").lower()})\n'
            continue
        if kind=='definitions':
            yield head+f'\tvar buf: FixedArray[u8,{len(expected)}]=fixed_new()\n\tlet n=web_dataset_definitions(edit dst: buf.as_mut_slice())\n\treturn n=={len(expected)} and buf.as_slice().eq_at(0,{lit(expected)})\n'
            continue
        if kind=='group':
            assert status=='0'
            code=bytes.fromhex(a[0].decode())
            yield head+f'\treturn web_expressions_test_group(mode: {tag}, code: {lit(code)}, facts: {lit(raw[len(a[0])+4:])}, expected: {lit(expected)})\n'
            continue
        if kind=='read':
            code=bytes.fromhex(a[0].decode())
            frames=b'\1\0\0\0v\1\0\0\0x' if tag else b''
            failure=0 if status=='0' else {b'resource LoadItem lowering':-16,b'resource LoadBound lowering':-16,b'resource LoadIndex lowering':-16}[expected]
            yield head+f'\treturn web_expressions_test_read(code: {lit(code)}, facts: {lit(raw[len(a[0])+4:])}, frames: {lit(frames)}, expected: {lit(expected)}, failure: {failure})\n'
            continue
        if kind=='wire':
            yield head+f'\treturn web_expressions_replay(flags: {tag}, src: {lit(a[0])}, error: {status}, expected: {lit(expected)})\n'
            continue
        if kind=='arity':
            yield head+f'\treturn web_expr_arity({tag})=={expected[0]}\n'
            continue
        if kind=='status':
            yield head+f'\treturn web_dataset_status({lit(bytes.fromhex(a[0].decode()))})=={str(expected==b"1").lower()}\n'
            continue
        if kind=='stepped': call=f'web_expr_page_call(id: {tag}, args: {lit(raw)}'
        elif kind=='scope': call=f'web_expr_scope(mode: {tag%16}, flags: {(tag>>4)%16}, shift: {(tag>>8)%256}, depth: {tag>>16}, frames: {lit(raw)}'
        elif kind=='policy': call=f'web_expr_policy(op: {tag%256}, id: {(tag>>8)%256}, checked: {str(bool(tag>>16)).lower()}'
        elif kind=='turn': call=f'web_dataset_turn(slots: {tag%256}, finite: {str(bool(tag&256)).lower()}, gated: {str(bool(tag&512)).lower()}'
        elif kind=='disposition': call=f'web_expr_disposition(row: {tag}'
        elif kind=='page': call=f'web_expr_page(op: {tag}, id: {int(a[0])}'
        elif kind=='finite': call=f'web_expr_finite_helper(enabled: {str(bool(tag)).lower()}'
        elif kind=='script': call=f'web_expr_script(script: {lit(a[0])}, head: {lit(a[1])}, helpers: {lit(a[2])}, encoder: {lit(a[3])}'
        elif kind=='conditional': call=f'web_expr_conditional(condition: {lit(a[0])}, yes: {lit(a[1])}, no: {lit(a[2])}'
        elif kind=='print': call=f'web_expr_print(form: {lit(a[0])}, args: {lit(raw[4+len(a[0]):])}'
        elif kind=='primitive': call=f'web_expr_primitive(op: {tag%256}, scalar: {str(tag>255).lower()}, left: {lit(a[0])}, right: {lit(a[1])}'
        elif kind in ('literal','scalar'): call=f'web_{"expr_literal" if kind=="literal" else "dataset_text"}(tag: {int(a[0])%8}, wrapped: {str(int(a[0])>7).lower()}, bits: {tag}, text: {lit(a[1])}'
        else: raise ValueError(kind)
        n=len(expected) if status=='0' else -5 if expected==b'invalid' else -4
        body=head+f'\tvar buf: FixedArray[u8,{max(1,n)}]=fixed_new()\n'
        body+=f'\tif {call}, edit dst: buf.as_mut_slice().take_mut({max(0,n)}))!={n}: return false\n'
        if n>0:
            body+=f'\tif not buf.as_slice().eq_at(0,{lit(expected)}): return false\n'
            body+=f'\treturn {call}, edit dst: buf.as_mut_slice().take_mut({n-1}))==-1\n'
        else: body+='\treturn true\n'
        yield body
    two['vectors']=sum(counts.values())
    two['by_kind']=dict(counts)
