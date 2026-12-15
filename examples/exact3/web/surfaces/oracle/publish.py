from pathlib import Path as P
from heads import pack,words

def reference(tree):
    s=(tree/'web/src/sdui/publish.rs').read_text()
    return ('mod reference {\n'+s[s.index('use crate::'):s.index('/// Appends')]+
        s[s.index('/// Find the closing'):]+
        'pub fn hoist(html:&str)->String{hoist_inline_styles(html)}\n}\n'+P('oracle/publish.rs').read_text().replace('fn main(){','fn main(){plans();')+
        P('oracle/plan.rs').read_text()+s[s.index('/// Appends'):s.index('/// Find the closing')])

def tests(lit):
    for i,line in enumerate(P('oracle/publish.tsv').read_text().splitlines()):
        name,*args=line.split('\t')
        fn=f'pub fn test_web_surfaces_{name}_{i}() -> bool:\n'
        if name=='plan':
            headers,src,answer=args
            raw,rows=pack(src.split(',') if src else [])
            yield fn+f'\t{words("rows",rows)}return web_plan_uses_sdui(store: {lit(raw)}, rows: rows.as_slice().take({len(rows)}), headers: {headers})=={answer}\n'
            continue
        if name=='files':
            yield fn+attachment(lit,*args)
            continue
        src,answer=args
        n=len(answer)//2
        fn+=f'\tvar dst: FixedArray[u8,{max(1,n)}]=fixed_new()\n'
        if name=='tag':
            fn+=f'\tlet n=web_push_surface_attr(tag: {lit(src)}, edit dst: dst.as_mut_slice())\n'
        elif name=='css':
            fn+=f'\tlet n=web_rewrite_dynamic_styles_to_cssom(source: {lit(src)}, edit dst: dst.as_mut_slice())\n'
        else:
            fn+=f'''\tvar a: FixedArray[u8,1024]=fixed_new()
\tvar b: FixedArray[u8,1024]=fixed_new()
\tvar c: FixedArray[u8,1024]=fixed_new()
\tvar rows: FixedArray[u32,128]=fixed_new()
\tlet n=web_surfaces_hoist(html: {lit(src)}, edit tmp: a.as_mut_slice(), edit sheet: b.as_mut_slice(), edit spans: rows.as_mut_slice(), edit tags: c.as_mut_slice(), edit dst: dst.as_mut_slice())
'''
        yield fn+f'\treturn n=={n} and dst.as_slice().eq_at(0,{lit(answer)})\n'

def attachment(lit,files,src,expected):
    raw,rows=pack(src.split(',') if src else [])
    result=expected.split(',')
    body=f'''\t{words("rows",rows)}var heap: FixedArray[u8,131072]=fixed_new()
\tvar table: FixedArray[u32,256]=fixed_new()
\tvar manifest: FixedArray[u8,32768]=fixed_new()
\tvar a: FixedArray[u8,32768]=fixed_new()
\tvar b: FixedArray[u8,32768]=fixed_new()
\tvar c: FixedArray[u8,32768]=fixed_new()
\tvar dst: FixedArray[u8,32768]=fixed_new()
\tvar spans: FixedArray[u32,512]=fixed_new()
\tvar changes: FixedArray[u32,512]=fixed_new()
\tvar next: FixedArray[u32,512]=fixed_new()
\tlet n=web_surfaces_attach(store: {lit(raw)}, rows: rows.as_slice().take({len(rows)}), files: {files}, edit heap: heap.as_mut_slice(), edit table: table.as_mut_slice(), edit manifest: manifest.as_mut_slice(), edit a: a.as_mut_slice(), edit b: b.as_mut_slice(), edit c: c.as_mut_slice(), edit dst: dst.as_mut_slice(), edit spans: spans.as_mut_slice(), edit changes: changes.as_mut_slice(), edit next: next.as_mut_slice())
\tif n!={len(result)//2}: return false
'''
    for j,x in enumerate(result):
        body+=f'\tif table[{j*2+1}]!={len(x)//2} or not heap.as_slice().eq_at(table[{j*2}],{lit(x)}): return false\n'
    return body+'\treturn true\n'
