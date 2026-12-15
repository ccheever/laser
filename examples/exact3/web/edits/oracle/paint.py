from ranges import literal as lit

def boolean(v): return str(bool(v)).lower()

def blob(data):
    return 'b"'+''.join(f'\\x{v:02x}' for v in data)+'"'

def check(row):
    kind,*args=row
    if kind=='plan':
        p,a,q,b,token,answer=args
        reason={10:'binding count changed',11:'token or theme is outside the fixed paint proof',
                12:'binding shape changed',14:'old binding is outside fixed paint literals',
                16:'a token has a computed, nested or unsupported reader',17:'no editable paint binding changed'}
        for name,words in [('p',p),('q',q)]:
            packed=b''.join(x.to_bytes(4,'little') for x in words)
            yield f'let {name}data={blob(packed)}'
            yield f'var {name}: FixedArray[u32,{len(words)}]=fixed_new()'
            yield f'for i in 0..<{len(words)}:'
            yield f'  {name}[i]={name}data.read_u32_le(i*4)'
        yield f'var mask: FixedArray[u32,{max(1,p[4])}]=fixed_new()'
        yield f'var changes: FixedArray[u32,{p[2]}]=fixed_new()'
        params=f'p: p.as_slice(), a: {blob(a)}, q: q.as_slice(), b: {blob(b)}'
        yield f'let status=web_edits_compare({params}, token: {boolean(token)}, edit changes: changes.as_mut_slice(), edit mask: mask.as_mut_slice().take_mut({p[4]}))'
        if 'Err' in answer:
            status=next(i for i,v in reason.items() if v==answer['Err'])
            yield f'if status!={status}: return false'
        else:
            yield 'if status>1: return false'
            for i in range(p[2]):
                yield f'if changes[{i}]!={int(i in answer["Ok"])}: return false'
            yield f'var slots: FixedArray[u64,{4*p[2]}]=fixed_new()'
            yield f'if web_edits_remaining({params}, changes: changes.as_slice(), edit slots: slots.as_mut_slice())!=0: return false'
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
                yield f'  if n=={len(s.encode())} and s.eq_at(0,{lit(s)}): mask=mask|{1<<j}'
            yield f'if mask!={(1<<len(rules))-1}: return false'
            yield f'if web_part_rule({call}, ordinal: {len(rules)}, edit dst: buf.as_mut_slice())!=0: return false'
    if kind=='surface':
        prop,value,leaves,error,css,paired=args
        yield 'var spans: FixedArray[u32,4]=fixed_new()'
        yield f'let text={lit(value)}'
        yield f'if web_edits_components(property: {lit(prop)}, value: text, edit spans: spans.as_mut_slice())!={-3 if error else len(leaves)}: return false'
        yield 'var state: FixedArray[u32,8]=fixed_new()'
        step=f'web_edits_surface_step(property: {lit(prop)}, value: text, '
        end='edit state: state.as_mut_slice())'
        call=step+'leaf: b"", paired: false, '+end
        yield f'if {call}!={-3 if error else 1}: return false'
        if error:
            yield 'var err: FixedArray[u8,96]=fixed_new()'
            yield f'if web_edits_surface_error(code: -3, edit dst: err.as_mut_slice())!={len(error)}: return false'
            yield 'let msg=err.as_slice()'
            yield f'if not msg.eq_at(0,{lit(error)}): return false'
            return
        for j,(part,decl,pair) in enumerate(leaves):
            yield f'if {call}!=2 or state[2]!={j}: return false'
            yield f'if state[{4+j*2}]!=spans[{j*2}] or state[{5+j*2}]!={len(part.encode())}: return false'
            call=step+f'leaf: {lit(decl)}, paired: {boolean(pair)}, '+end
        yield f'if {call}!=0 or state[3]!={int(paired)}: return false'
        for j,(part,_,_) in enumerate(leaves):
            yield f'if spans[{j*2+1}]!={len(part.encode())} or not text.eq_at(spans[{j*2}],{lit(part)}): return false'
        (a,b)=([lit(v[1]) for v in leaves]+['b""']*2)[:2]
        yield 'var buf: FixedArray[u8,1024]=fixed_new()'
        yield f'let n=web_surface_paint(site: 0, property: {lit(prop)}, count: {len(leaves)}, first: {a}, second: {b}, edit dst: buf.as_mut_slice())'
        yield 'let s=buf.as_slice()'
        yield f'if n!={len(css.encode())} or not s.eq_at(0,{lit(css)}): return false'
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

        yield 'var tags: FixedArray[u32,21]=fixed_new()'
        yield 'var nums: FixedArray[u64,21]=fixed_new()'
        yield 'var pair: FixedArray[u32,2]=fixed_new()'
        slots=[site]
        for i,(parent,key) in enumerate(site_keys,1):
            obj=slots[parent]
            v=obj.get(key) if isinstance(obj,dict) else None
            slots.append(v)
            if isinstance(obj,dict) and key in obj:
                tag=3 if isinstance(v,str) else 2 if isinstance(v,int) else 1
                yield f'tags[{i}]={tag}'
                if tag==2: yield f'nums[{i}]={v}'
        strings=params.split(', lo:')[0]
        expected=3 if answer else int('omitted' in (site.get('origins') or {}))
        yield f'if web_edits_site(tags: tags.as_slice(), numbers: nums.as_slice(), {strings}, edit pair: pair.as_mut_slice())!={expected}: return false'
        if answer:
            assert answer==slots[18:20]
            yield 'if pair[0]!=18 or pair[1]!=19: return false'

def generate(rows):
    yield from site_requests()
    for index,row in enumerate(rows):
        yield f'pub fn test_web_edits_{row[0]}_{index}() -> bool:'
        statements=list(check(row))
        assert statements
        for s in statements: yield '  '+s
        yield '  return true'

def site_requests():
    yield 'pub fn test_web_edits_site_loans() -> bool:'
    yield '  var buf: FixedArray[u8,16]=fixed_new()'
    for slot,(parent,key) in enumerate(site_keys,1):
        yield f'  if web_edits_site_key(slot: {slot}, edit key: buf.as_mut_slice())!={256*parent+len(key)}: return false'
        yield '  if true:'
        yield f'    let k{slot}=buf.as_slice()'
        yield f'    if not k{slot}.eq_at(0,{lit(key)}): return false'
    yield '  return web_edits_site_key(slot: 21, edit key: buf.as_mut_slice())==0'

site_keys=[(0,'origins'),(1,'omitted'),(2,'text_color'),(3,'record'),
           (4,'applying'),(4,'declaration'),(4,'alias'),(0,'site'),(8,'source'),
           (5,'file'),(6,'file'),(7,'file'),(0,'file'),(9,'start'),(9,'end'),
           (5,'start'),(5,'end'),(4,'dial'),(4,'token'),(0,'selections')]
