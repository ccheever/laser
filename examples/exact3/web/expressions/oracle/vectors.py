from pathlib import Path
import struct,collections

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
    for i,row in enumerate(rows):
        kind,tag,data,status,answer=row.split('\t')
        if only and kind not in only: continue
        counts[kind]+=1
        tag=int(tag)
        raw=bytes.fromhex(data)
        a=list(items(raw))
        expected=bytes.fromhex(answer)
        head=f'pub fn test_web_expressions_{kind}_{i}() -> bool:\n\tfacets fuel\n'
        if kind=='wire':
            yield head+f'\treturn web_expressions_replay(flags: {tag}, src: {lit(a[0])}, error: {status}, expected: {lit(expected)})\n'
            continue
        if kind=='arity':
            yield head+f'\treturn web_expr_arity({tag})=={expected[0]}\n'
            continue
        if kind=='disposition': call=f'web_expr_disposition(row: {tag}'
        elif kind=='page': call=f'web_expr_page(op: {tag}, id: {int(a[0])}'
        elif kind=='finite': call=f'web_expr_finite_helper(enabled: {str(bool(tag)).lower()}'
        elif kind=='script': call=f'web_expr_script(script: {lit(a[0])}, head: {lit(a[1])}, helpers: {lit(a[2])}, encoder: {lit(a[3])}'
        elif kind=='conditional': call=f'web_expr_conditional(condition: {lit(a[0])}, yes: {lit(a[1])}, no: {lit(a[2])}'
        elif kind=='print': call=f'web_expr_print(form: {lit(a[0])}, args: {lit(raw[4+len(a[0]):])}'
        elif kind=='primitive': call=f'web_expr_primitive(op: {tag%256}, scalar: {str(tag>255).lower()}, left: {lit(a[0])}, right: {lit(a[1])}'
        elif kind=='scalar': call=f'web_dataset_text(tag: {int(a[0])%8}, wrapped: {str(int(a[0])>7).lower()}, bits: {tag}, text: {lit(a[1])}'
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
