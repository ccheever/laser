import json
from pathlib import Path

def lit(b):
    return 'b"'+''.join(f'\\x{v:02x}' for v in b)+'"'

def test(name, lines):
    return f'\n@export_abi\nfn test_ce_windows_{name}() -> bool:\n\tfacets no_gc, fuel\n\t'+'\n\t'.join(lines+['return true',''])

def generate():
    tests=Path("oracle/replay.lsrk").read_text()
    registry=[f'var {k}: FixedArray[{v}]=fixed_new()' for k,v in
              [('rows','u64,49'),('pool','u8,128'),('header','u64,5'),('url','u8,32'),('ids','u32,16'),('closed','u8,16')]]
    registry+=["rows[0]=0", "header[4]=0", "for i in 0..<16:", "\tids[i]=0", "\tclosed[i]=0"]
    registry+=['if not ce_exact_app_new(edit header: header.as_mut_slice(), edit url: url.as_mut_slice(), plan: 7): return false']
    issued=0
    prefixes=[]
    errors={'invalid nav snapshot magic':3,'truncated nav snapshot':4,
            'invalid utf-8 in nav snapshot':5,'trailing bytes in nav snapshot':6}
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        tag,*values=line.split('\t')
        if tag=='registry':
            op,sid,arg,n,scheme,epoch,path,found,closed,calls=values
            issued+=op=='add'
            code=['add','set','remove','close','scheme','fence'].index(op)
            args=', '.join(f'edit {k}: {k}.as_mut_slice()' for k in ['rows','pool','header','url','ids','closed'])
            registry.append(f'if not ce_windows_registry_case({args}, op: {code}, sid: {sid}, arg: {lit(arg.encode())}, value: {scheme if code==4 else issued}, count: {n}, scheme: {scheme}, epoch: {epoch}, path: {lit(path.encode())}, matched: {str(found!="-").lower()}, expected: {0 if found=="-" else found}, mask: {closed}, calls: {lit(json.loads(calls))}): return false')
        if tag in ('digest','encode'):
            words,txt,want=values
            a=json.loads(words)
            body=[f'var rows: FixedArray[u64,{len(a)}]=fixed_new()']+[f'rows[{j}]={v}' for j,v in enumerate(a)]
            data=lit(bytes.fromhex(txt))
            if tag=='digest':
                body.append(f'if ce_nav_snapshot_route_table_digest(rows: rows.as_slice(), text: {data})!={want}: return false')
            else:
                sample=bytes.fromhex(want)
                body.extend([f'var dst: FixedArray[u8,{len(sample)}]=fixed_new()',
                    f'if ce_nav_snapshot_encode(words: rows.as_slice(), text: {data}, edit dst: dst.as_mut_slice())!={len(sample)}: return false',
                    f'if not dst.as_slice().eq_at(0,{lit(sample)}): return false'])
            tests+=test(tag+str(i),body)
        if tag=='decode':
            inp,want=values
            err=errors.get(want,0)
            out=lit([] if err else bytes.fromhex(want))
            tests+=test('decode'+str(i),[f'if not ce_windows_decode_case(src: {lit(bytes.fromhex(inp))}, err: {err}, want: {out}): return false'])
        if tag=='prefix':
            n,error=values
            assert int(n)==len(prefixes)
            prefixes.append(errors[error])
            prefix_src=sample
    tests+=test('prefixes',[f'let src={lit(prefix_src)}',f'let errors={lit(prefixes)}',
        'for i in 0..<errors.len:', '\tif not ce_windows_decode_case(src: src.take(i), err: as_u32(errors[i]), want: b""): return false'])
    import more
    tests+=more.cases(test,lit)
    import effects, wide
    return tests+test('registry',registry)+effects.cases(test)+'\n'+wide.cases(test,lit)
