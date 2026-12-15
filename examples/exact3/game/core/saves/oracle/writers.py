from pathlib import Path


def buf(name, n, kind=8):
    print(f'\tvar {name}: FixedArray[u{kind}, {n}]=fixed_new()')


def digest(literal):
    for i, line in enumerate(Path('digest.tsv').read_text().splitlines()):
        tick, covers, expected = line.split()
        print(f'pub fn test_gc_saves_digest_{i}() -> bool:')
        buf('resources',4,64)
        buf('columns',3,64)
        print('\tresources[0]=3\n\tresources[1]=7\n\tresources[2]=8\n\tcolumns[0]=12\n\tcolumns[2]=8')
        moves=literal((2).to_bytes(8,'little')+b'mv')
        caps=literal(b''.join(len(s).to_bytes(4,'little')+s for s in [b'abc',b'state',b'empty',b'']))
        print(f'\tlet hash=gc_saves_digest(tick: {tick}, hz: 60, seed: 8, args: b"abc", allocator: 2, resources: resources.as_slice(), pending: b"pending", moves: {moves}, covers: {covers}, messages: b"out", cues: b"fx", emitted: 42, columns: columns.as_slice(), caps: {caps})')
        print(f'\treturn hash.code==0 and hash.value=={expected}')


def write(literal):
    for i, line in enumerate(Path('write.tsv').read_text().splitlines()):
        meta,ids,*blobs=line.split('\t')
        logic,content,hz,tick,seed,columns,digest,compress=meta.split()
        words=ids.split()
        shape,args,sealed,alloc,shapes,values,inp,msg,cues,caps,expected=map(lambda b:literal(bytes.fromhex(b)),blobs)
        size=len(blobs[-1])//2
        print(f'pub fn test_gc_saves_write_{i}() -> bool:')
        buf('entries',len(words),64)
        for j,word in enumerate(words):
            print(f'\tentries[{j}]={word}')
        buf('tags',len(words)//3,32)
        buf('dst',size+128)
        buf('empty',1,64)
        call=f'gc_saves_write(logic: {logic}, content: {content}, hz: {hz}, tick: {tick}, seed: {seed}, args_shape: {shape}, args: {args}, sealed: {sealed}, allocator: {alloc}, columns: {columns}, entries: entries.as_slice(), shapes: {shapes}, values: {values}, omit: empty.as_slice().take(0), compress: {compress}, content_bytes: false, input: {inp}, messages: {msg}, cues: {cues}, digest: {digest}, caps: {caps}, edit tags: tags.as_mut_slice(), edit dst: dst.as_mut_slice()'
        print(f'\tlet small={call}.take_mut({size-1}))')
        print('\tif small.status!=3 or small.length!=0: return false')
        print(f'\tlet result={call}.take_mut({size}))')
        print(f'\treturn result.status==0 and result.length=={size} and dst.as_slice().eq_at(0, {expected})')
