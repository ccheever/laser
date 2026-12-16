from pathlib import Path as P
import re

def fixtures(stream):
    calls=re.findall(r'(let island_\w+ = .*?)(?:let (?:out|head) = emit_streaming_document_head\(&)(StreamingHeadConfig \{.*?\})\)',stream,re.S)
    assert len(calls)==2
    return 'fn original_heads(){'+''.join('{'+setup+'head('+cfg+');}' for setup,cfg in calls)+'}'

def pack(values):
    raw=''
    rows=[]
    for x in values:
        rows.extend([len(raw)//2,len(x)//2])
        raw+=x
    return raw,rows

def words(name,rows):
    return f'var {name}: FixedArray[u32,{max(1,len(rows))}]=fixed_new()\n\t'+''.join(f'{name}[{i}]={v}\n\t' for i,v in enumerate(rows))

def tests(lit):
    for i,row in enumerate(P('oracle/heads.tsv').read_text().splitlines()):
        count,css,values,answer=row.split('\t')
        raw,rows=pack(values.split(','))
        body=f'''pub fn test_web_surfaces_head_{i}() -> bool:
\t{words("rows",rows)}var scratch: FixedArray[u8,2048]=fixed_new()
\tvar spans: FixedArray[u32,32]=fixed_new()
\tvar dst: FixedArray[u8,4096]=fixed_new()
\tvar ends: FixedArray[u32,4]=fixed_new()
\tlet n=web_emit_streaming_document_head(store: {lit(raw)}, rows: rows.as_slice(), count: {count}, css: {css}, edit scratch: scratch.as_mut_slice(), edit spans: spans.as_mut_slice(), edit dst: dst.as_mut_slice(), edit ends: ends.as_mut_slice())
'''
        if answer.startswith('-'):
            yield body+'\treturn n=='+answer+'\n'
            continue
        parts=answer.split(',')
        expected=''.join(parts)
        for index in range(4):
            body+=f'\tif ends[{index}]!={len("".join(parts[:index+1]))//2}: return false\n'
        yield body+f'\treturn n=={len(expected)//2} and dst.as_slice().eq_at(0,{lit(expected)})\n'

def parts(lit):
    # The same vectors through the windowed protocol, one window per field.
    for i,row in enumerate(P('oracle/heads.tsv').read_text().splitlines()):
        count,css,values,answer=row.split('\t')
        raw,rows=pack(values.split(','))
        body=f'''pub fn test_web_surfaces_head_parts_{i}() -> bool:
\t{words("rows",rows)}var sink: FixedArray[u8,4096]=fixed_new()
\tvar ends: FixedArray[u32,4]=fixed_new()
\tlet n=web_surfaces_test_drive(store: {lit(raw)}, rows: rows.as_slice(), count: {count}, css: {css}, w: 512, edit sink: sink.as_mut_slice(), edit ends: ends.as_mut_slice())
'''
        if answer.startswith('-'):
            yield body+'\treturn n=='+answer+'\n'
            continue
        parts=answer.split(',')
        expected=''.join(parts)
        for index in range(4):
            body+=f'\tif ends[{index}]!={len("".join(parts[:index+1]))//2}: return false\n'
        yield body+f'\treturn n=={len(expected)//2} and sink.as_slice().eq_at(0,{lit(expected)})\n'
