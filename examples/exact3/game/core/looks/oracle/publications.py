def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'

def projection(raw):
    blob=bytearray()
    def span(data):
        at=len(blob)
        blob.extend(data)
        return f'GcSpan(first: {at}, count: {len(data)})'
    yield 'pub fn test_gc_looks_projection() -> bool:'
    yield '\tvar p=GcLooksProjection(live: 0, logged: 0, serial: 0)'
    for name,kind,n in [('names','u64',24),('text','u8',48),('data','u64',24),('log','u64',48),('stack','u32',16),('schema','u32',6),('debug','u8',160)]:
        yield f'\tvar {name}: FixedArray[{kind}, {n}]=fixed_new()'
    yield '\tschema[0]=13\n\tschema[1]=4\n\tschema[2]=6\n\tschema[5]=6'
    params='edit names: names.as_mut_slice(), edit text: text.as_mut_slice()'
    put=f'edit p:, {params}, edit data: data.as_mut_slice(), edit log: log.as_mut_slice(), blob: GC_LOOKS_HUD'
    for i,line in enumerate(raw.splitlines()):
        if line.startswith('A '):
            serial=line.split()[1]
            yield f'\tif not gc_looks_projection_begin(edit p:, edit log: log.as_mut_slice(), serial: {serial}): return false'
        if line.startswith('V '):
            _,name,shape,value,born=line.split()
            yield f'\tschema[3]={9 if shape=="1" else 3}'
            declaration=f'gc_publication_named(name: {span(name.encode())}, shape: {shape})'
            yield f'\tlet v{i}=gc_publish_new(declaration: {declaration}, schema: schema.as_slice(), blob: GC_LOOKS_HUD, bytes: {span(bytes.fromhex(value))}, edit stack: stack.as_mut_slice())'
            yield f'\tif v{i}.refusal.unit_code!=4: return false'
            yield f'\tif gc_looks_project({put}, change: gc_publish_publication_change_stated(v{i}))!=0: return false'
            yield f'\tlet c{i}=gc_looks_publication_change(log: log.as_slice(), index: p.logged-1)'
            yield f'\tif c{i}.value.born!={born} or not c{i}.stated: return false'
        if line.startswith('D '):
            _,name,shape,status,value=line.split()
            yield f'\tlet d{i}=gc_looks_read_publication({params}, data: data.as_slice(), name: b"{name}", requested: {shape})'
            yield f'\tif d{i}.status!={status} or d{i}.requested!={shape}: return false'
            if status=='1':
                yield f'\tif not gc_looks_bytes_equal(blob: GC_LOOKS_HUD, a: d{i}.bytes, b: {span(bytes.fromhex(value))}): return false'
            if status=='2':
                published=2 if serial=='2' and name=='switch' else 1
                yield f'\tif d{i}.published!={published}: return false'
        if line.startswith('E '):
            _,n,equal=line.split()
            if n=='0':
                name=span(b'score')
                yield f'\tlet score=GcPublish(declaration: gc_publication_named(name: {name}, shape: 4), bytes: {span(bytes(4))}, refusal: GcPublishPublicationRefusal(node: 0, actual: 0, limit: 0, unit_code: 4), born: 0)'
            yield f'\tlet rhs{i}=GcPublish(declaration: gc_publication_named(name: {name}, shape: 5), bytes: {span(int(n).to_bytes(4,"little"))}, refusal: score.refusal, born: 0)'
            yield f'\tif gc_publish_equal(blob: GC_LOOKS_HUD, a: score, b: rhs{i})!={str(equal=="1").lower()}: return false'
        if line.startswith('J '):
            want=line[2:].encode()
            yield f'\tif gc_publish_debug(edit dst: debug.as_mut_slice(), blob: GC_LOOKS_HUD, v: score)!={len(want)}: return false'
            yield f'\tif not gd_match(src: debug.as_slice(), pat: {literal(want)}, at: 0): return false'
    yield '\tif not gc_looks_projection_begin(edit p:, edit log: log.as_mut_slice(), serial: 3): return false'
    yield '\tif p.logged!=1: return false'
    yield '\tlet first=gc_looks_publications(data: data.as_slice(), index: 0)'
    yield f'\tif gc_looks_project({put}, change: gc_publish_publication_change_withdrawn(first.declaration.name))!=0: return false'
    yield f'\tif gc_looks_publication({params}, name: b"switch")!=0: return false'
    yield f'\tif gc_looks_project({put}, change: gc_publish_publication_change_stated(first))!=0: return false'
    yield '\tlet again=gc_looks_publications(data: data.as_slice(), index: 1)'
    yield '\treturn p.live==2 and again.born==3'
    yield f'const GC_LOOKS_HUD: Slice[u8]={literal(blob)}'
