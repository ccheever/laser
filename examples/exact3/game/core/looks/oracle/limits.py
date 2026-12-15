def limit(line,i):
    _,words,fields,raw,path,n,cap,unit=line.split()
    words=list(map(int,words.split(',')))
    labels=fields[1:-1].split(',')
    assert len(labels)*3==len(words)
    node=0
    if path not in ('-','<value>'):
        def name(j):
            return '.'.join(labels[k] for k in range(j+1) if labels[k] and words[k*3+2]>j*3)
        node=next(j*3 for j in range(len(labels)) if name(j)==path)
    data=''.join('\\x'+raw[j:j+2] for j in range(0,len(raw),2))
    yield f'pub fn test_gc_looks_limit_{i}() -> bool:'
    yield f'\tvar a: FixedArray[u32, {len(words)}]=fixed_new()'
    yield '\tvar stack: FixedArray[u32, 32]=fixed_new()'
    for k,v in enumerate(words):
        if v: yield f'\ta[{k}]={v}'
    yield f'\tlet r=gc_publish_limit(schema: a.as_slice(), bytes: b"{data}", edit stack: stack.as_mut_slice())'
    yield f'\treturn r.unit_code=={unit} and r.node=={node} and r.actual=={n} and r.limit=={cap}'
