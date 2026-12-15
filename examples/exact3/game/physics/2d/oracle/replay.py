"""Construct typed calls from Rust leaf words, comparing all returned fields."""
import re

def signature(args):
    fields=[]
    names=[]
    for part in args.split(','):
        chunks=part.strip().split(': ')
        names.append(chunks[0])
        if len(chunks)>1:
            fields.extend((name,chunks[1]) for name in names)
            names=[]
    return fields

def suite(code,vectors):
    types={k:signature(','.join(v.strip().splitlines()).replace('\t',''))
           for k,v in re.findall(r'(?m)^record (\w+):\n((?:\t.+\n)+)',code)}
    api={k:(signature(a),r) for k,a,r in re.findall(r'(?m)^pub fn p2_(\w+)\((.*)\) -> (\w+):',code)}
    cases=[]
    for name,args,expected in vectors:
        lines=[]
        args=iter(args)
        changes={}
        if name=='schedule':
            expected,roots,sequence,groups=expected
            changes={'edit roots':roots,'edit sequence':sequence,'edit groups':groups}
        want=iter(expected)
        def literal(t):
            if t in types:
                return t+'('+','.join(f'{label}: {literal(ft)}' for label,ft in types[t])+')'
            n=next(args)
            if t.startswith('Slice['):
                var='v'+str(len(lines))
                lines.append(f'var {var}: FixedArray[u32, {max(1,len(n))}]=fixed_new()')
                lines.extend(f'{var}[{i}]={v}' for i,v in enumerate(n))
                return f'{var}.as_slice().take({len(n)})'
            if t=='bool':return str(bool(n)).lower()
            if t in ('f32','f64'):return f'{t}_from_bits({n})'
            return str(n)
        def compare(t,path):
            if t in types:
                for label,ft in types[t]:compare(ft,path+'.'+label)
            else:
                n=next(want)
                if is_nan(t,n):
                    lines.append(f'if {path}=={path}: return false')
                    return
                if t=='bool':n=str(bool(n)).lower()
                if t in ('f32','f64'):path=f'{t}_to_bits({path})'
                lines.append(f'if {path}!={n}: return false')
        params,result=api[name]
        def param(label,t):
            if label.startswith('edit '):
                n=next(args)
                var=label.split()[1]
                lines.append(f'var {var}: FixedArray[u32, {max(1,n)}]=fixed_new()')
                return f'{label}: {var}.as_mut_slice().take_mut({n})'
            return f'{label}: {literal(t)}'
        call=', '.join(param(label,t) for label,t in params)
        lines.append(f'let r=p2_{name}({call})')
        compare(result,'r')
        for key,words in changes.items():
            var=key.split()[1]
            for i,word in enumerate(words):
                lines.append(f'if {var}[{i}]!={word}: return false')
        assert not list(args) and not list(want),name
        lines.append('return true')
        cases.append(f'pub fn test_p2_{len(cases)}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(lines))
    main='@export_abi\npub fn p2_replay() -> u32:\n\tfacets fuel\n'
    main+=''.join(f'\tif not test_p2_{i}(): return {i+1}\n' for i in range(len(cases)))
    return '\n'+'\n'.join(cases)+'\n'+main+'\treturn 0\n'

def minimal(code,rows):
    # Keep the dependency closure for the specific workload being mutated.
    chunks=re.split(r'(?m)(?=^(?:pub )?(?:fn|record|const|sum) )',code.replace('@export_abi\n',''))
    defs={}
    for chunk in chunks:
        m=re.match(r'(?:pub )?(?:fn|record|const|sum) (\w+)',chunk)
        if m:defs[m[1]]=chunk
    keep=set()
    queue=['p2_'+name for name,*_ in rows]
    while queue:
        key=queue.pop()
        if key in defs and key not in keep:
            keep.add(key)
            queue.extend(re.findall(r'\b\w+\b',defs[key]))
    return '\n'.join(v for k,v in defs.items() if k in keep)

def mutations(code,rows,seeds):
    # Each mutant has a separate namespace. Its test succeeds only on a
    # different return value. A compile error or trap is never enough.
    pieces=[]
    for i,(before,after,op,ids) in enumerate(seeds):
        selected=[v for v in rows if v[0]==op]
        selected=[selected[int(j)] for j in ids.split()]
        body=minimal(code,selected)
        assert selected and before in body,(before,op)
        body=body.replace(before,after,1)
        cases=suite(body,selected).split('@export_abi')[0].replace('pub fn test_p2_', 'fn witness_p2_')
        assert 'fn witness_p2_' in cases
        names=re.findall(r'(?m)^(?:pub )?(?:fn|record|const|sum) (\w+)',body+cases)
        prefix=f'fault{i}_'
        pieces.append(re.sub(r'\b(?:'+'|'.join(names)+r')\b',lambda m:prefix+m[0],(body+cases).replace('pub fn ','fn ')))
        pieces.append(f'pub fn test_fault_{i}() -> bool:\n\tfacets fuel')
        for j in range(len(selected)):
            pieces.append(f'\tif not {prefix}witness_p2_{j}(): return true')
        pieces.append('\treturn false\n')
    return '\n'.join(pieces)

def is_nan(t,n):
    if t=='f32':return (n&0x7fffffff)>0x7f800000
    if t=='f64':return (n&0x7fffffffffffffff)>0x7ff0000000000000
    return False

def result_types(code):
    types={k:signature(','.join(v.strip().splitlines()).replace('\t',''))
           for k,v in re.findall(r'(?m)^record (\w+):\n((?:\t.+\n)+)',code)}
    def leaves(t):
        if t in types:
            for _,field in types[t]:yield from leaves(field)
        else:yield t
    return {k:list(leaves(t)) for k,t in re.findall(r'(?m)^pub fn p2_(\w+)\(.*\) -> (\w+):',code)}

def equal_result(types,name,left,right):
    if name=='schedule':
        if left[1:]!=right[1:]:return False
        left,right=left[0],right[0]
    if len(types[name])!=len(left) or len(left)!=len(right):return False
    return all(x==y or is_nan(t,x) and is_nan(t,y)
               for t,x,y in zip(types[name],left,right))

def compare_harvest(code,fresh,frozen):
    types=result_types(code)
    assert len(fresh)==len(frozen),(len(fresh),len(frozen))
    for i,(a,b) in enumerate(zip(fresh,frozen)):
        assert a[:2]==b[:2] and equal_result(types,a[0],a[2],b[2]),(i,a,b)
