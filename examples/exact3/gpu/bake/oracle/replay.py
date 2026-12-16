from pathlib import Path
import os,struct
s=Path(os.environ['S'])
def literal(raw):
    return 'b"'+''.join('\\x%02x'%x for x in raw)+'"'
def packed(numbers):
    if numbers=="-": return literal(b"")
    return literal(b''.join(struct.pack('<I',int(n)) for n in numbers.split(',')))
with (s/'replay.lsrk').open('w') as f:
    from join import join
    print(join(),file=f)
    for part in ['oracle/replay']:
        print(Path(part+'.lsrk').read_text(),file=f)
    for i,line in enumerate(Path('oracle/vectors').read_text().splitlines()):
        tag,*args=line.split()
        if os.getenv("GB_TAGS") and tag not in os.environ["GB_TAGS"].split(","): continue
        def raw(s):
            return literal(bytes.fromhex(s.replace('-','')))
        if tag=='coordinate':
            a,b=args
            expr=f'gb_compare(input: {packed(a)}, expected: {packed(b)})'
        elif tag=='command':
            op,target,mode,index,count,packet=args
            expr=f'gb_packet(op: {op}, target: {target}, mode: {mode}, index: {index}, count: {count}, expected: {raw(packet)})'
        elif tag=='game':
            present,s,code,expected=args
            expr=f'gb_plan(present: {present}, s: {raw(s)}, code: {code}, expected: {packed(expected)})'
        elif tag=='key':
            text,key=args
            expr=f'gb_digest(text: {raw(text)}, expected: {raw(key)})'
        elif tag=='binding':
            fields,expected=args
            expr=f'gb_kind(data: {packed(fields)}, expected: {expected})'
        elif tag=='slots':
            stage,n,b,r,expected=args
            expr=f'gb_stage(stage: {stage}, layouts: {n}, bindings: {packed(b)}, runtime: {packed(r)}, expected: {packed(expected)})'
        elif tag=='sampler':
            src,ok,text=args
            expr=f'gb_hlsl(src: {raw(src)}, ok: {ok}, expected: {raw(text)})'
        elif tag=='probe':
            success,stdout,ok=args
            expr=f'gb_spirv_open(success: {success}, stdout: {raw(stdout)})=={ok}'
        elif tag=='pipe':
            words,data,rejected=args
            expr=f'gb_pipe(input: {packed(words)}, bytes: {raw(data)}, rejected: {rejected})'
        elif tag=='route':
            sdk,reason=args
            expr=f'gb_routing(previous: 2, found: false, sdk: {raw(sdk)}, op: 5, text: {raw(reason)})'
        elif tag=='abi':
            expr=f'gb_abi({raw(args[0])})'
        elif tag=='filter':
            offsets,graph,expected=args
            expr=f'gb_samples(offsets: {packed(offsets)}, graph: {packed(graph)}, expected: {raw(expected)})'
        elif tag=='variants':
            ops,keys,hashes,code,expected,requested=args
            expr=f'gb_variant_test(ops: {packed(ops)}, keys: {raw(keys)}, hashes: {raw(hashes)}, code: {code}, expected: {raw(expected)}, requested: {raw(requested)})'
        elif tag=='layout':
            expr=f'gb_layout_test(bytes: {raw(args[0])}, expected: {raw(args[1])})'
        elif tag=='output':
            mode,sdk,arguments,status,data,expected=args
            expr=f'gb_output_test(mode: {mode}, sdk: {raw(sdk)}, args: {raw(arguments)}, status: {raw(status)}, data: {raw(data)}, expected: {raw(expected)})'
        elif tag=='hold':
            expr=f'gb_hold_test(s: {raw(args[0])}, expected: {packed(args[1])})'
        elif tag=='override':
            expr=f'gb_override_test(name: {raw(args[0])}, expected: {raw(args[1])})'
        elif tag=='compact':
            src,pairs,code,expected,data=args
            expr=f'gb_ranges(src: {raw(src)}, pairs: {packed(pairs)}, code: {code}, expected: {packed(expected)}, bytes: {raw(data)})'
        else:
            raise ValueError(line)
        print(f'pub fn test_{tag}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}',file=f)
    if not os.getenv('GB_TAGS'):
        from owned_cases import suite
        for vectors in sorted(Path('oracle/owned').glob('*.vectors')):
            for text in suite(vectors.stem):
                print(text,file=f)
