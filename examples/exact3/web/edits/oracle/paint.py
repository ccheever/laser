from ranges import literal as lit

def boolean(v): return str(bool(v)).lower()

def check(row):
    kind,*args=row
    if kind=='rule':
        name,value,parsed,error,rules=args
        call=f'name: {lit(name)}, value: {lit(value)}, parsed: {boolean(parsed)}'
        # BTreeSet iteration is sorted. Check cardinality and exact membership.
        yield 'var buf: FixedArray[u8,2048]=fixed_new()'
        if error:
            yield f'if web_part_rule({call}, ordinal: 0, edit dst: buf.as_mut_slice())!=-3: return false'
            yield f'if web_edits_invalid(part: web_edits_part({lit(name)}), edit dst: buf.as_mut_slice())!={len(error)}: return false'
            yield f'let s=buf.as_slice()'
            yield f'if not s.eq_at(0,{lit(error)}): return false'
        else:
            yield 'var mask: u32=0'
            yield f'for i in 0..<{len(rules)}:'
            yield f'  let n=web_part_rule({call}, ordinal: i, edit dst: buf.as_mut_slice())'
            yield '  let s=buf.as_slice()'
            for j,s in enumerate(rules):
                yield f'  if n=={len(s)} and s.eq_at(0,{lit(s)}): mask=mask|{1<<j}'
            yield f'if mask!={(1<<len(rules))-1}: return false'
            yield f'if web_part_rule({call}, ordinal: {len(rules)}, edit dst: buf.as_mut_slice())!=0: return false'
    if kind=='surface':
        prop,value,leaves,error,css,paired=args
        yield 'var spans: FixedArray[u32,4]=fixed_new()'
        yield f'let text={lit(value)}'
        yield f'if web_edits_components(property: {lit(prop)}, value: text, edit spans: spans.as_mut_slice())!={-3 if error else len(leaves)}: return false'
        if error: return
        for j,(part,_,_) in enumerate(leaves):
            yield f'if spans[{j*2+1}]!={len(part)} or not text.eq_at(spans[{j*2}],{lit(part)}): return false'
        (a,b)=([lit(v[1]) for v in leaves]+['b""']*2)[:2]
        yield 'var buf: FixedArray[u8,1024]=fixed_new()'
        yield f'let n=web_surface_paint(site: 0, property: {lit(prop)}, count: {len(leaves)}, first: {a}, second: {b}, edit dst: buf.as_mut_slice())'
        yield 'let s=buf.as_slice()'
        yield f'if n!={len(css)} or not s.eq_at(0,{lit(css)}): return false'
    if kind=='eligible':
        yield 'for i in 0..<257:'
        yield '  let expected='+' or '.join(f'i=={i}' for i in args[0])
        yield '  if web_paint_eligible(kind: 1, id: i, written: true)!=expected: return false'
        yield '  if web_paint_eligible(kind: 0, id: i, written: true) or web_paint_eligible(kind: 1, id: i, written: false): return false'
    if kind=='literal':
        yield f'if web_paint_literal_color({lit(args[0])})!={boolean(args[1])}: return false'
    if kind=='direct':
        site,answer=args
        rec=(site['origins'] or {}).get('omitted',{}).get('text_color',{}).get('record',{})
        src=site['site']['source']
        app=rec.get('applying',{})
        fields=[src.get('start'),src.get('end'),app.get('start'),app.get('end'),rec.get('dial'),rec.get('token')]
        mask=sum(1<<i for i,v in enumerate(fields) if v is not None)
        files=[rec.get(k,{}).get('file','') for k in ('applying','declaration','alias')]+[site['file']]
        params=', '.join(k+': '+lit(v) for k,v in zip(['applying','declaration','alias','file'],files))
        for k,v in zip(['lo','hi','start','end'],fields): params+=f', {k}: {v or 0}'
        yield f'if web_paint_direct({params}, present: {mask}, selected: {boolean("selections" in site)})!={boolean(answer)}: return false'

def generate(rows):
    for index,row in enumerate(rows):
        yield f'pub fn test_web_edits_{row[0]}_{index}() -> bool:'
        statements=list(check(row))
        assert statements
        for s in statements: yield '  '+s
        yield '  return true'
