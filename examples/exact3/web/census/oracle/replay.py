from pathlib import Path


def lit(data):
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in [34,92] else f'\\x{x:02x}' for x in data) + '"'


def raw(s):
    return lit(bytes.fromhex(s))


def writer(call, expected, extra=''):
    n = len(expected)
    return f'''var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
let n={call}
return n=={n} and dst.as_slice().eq_at(0,{lit(expected)}){extra}'''


def replay(row):
    op,*args = row.split('\t')
    if args[-1] == '-':
        args[-1] = ''
    if op == 'one':
        count,text = args
        return writer(f'web_census_one_handler(count: {count}, edit dst: dst.as_mut_slice())',text.encode())
    if op == 'record':
        key,mask = args
        return f'return web_census_record({raw(key)})=={mask}'
    if op == 'handlers':
        events,count,total,msg = args
        return writer(f'web_census_handler_count(data: {raw(events)}, dead: b"", count: {count}, total: {total}, selected: 0, routed: false, cold: false,checked: true, edit dst: dst.as_mut_slice())',bytes.fromhex(msg))
    if op == 'finish':
        events,live,mixed,settled,msg = args
        head = f'var marks: FixedArray[u8,{max(1,len(settled)//2)}]=fixed_new()\n'
        return head + writer(f'web_census_finish(data: {raw(events)}, live: {live}, mixed: {mixed}, edit settled: marks.as_mut_slice(), edit dst: dst.as_mut_slice())',bytes.fromhex(msg),f' and marks.as_slice().eq_at(0,{raw(settled)})')
    if op in ['data','account']:
        word,msg = args
        arg = 'word' if op=='data' else 'name'
        return writer(f'web_census_{op}({arg}: {raw(word)}, edit dst: dst.as_mut_slice())',bytes.fromhex(msg))
    if op == 'region':
        edges,parent,arm,answer = args
        return f'return web_census_repeated(edges: {raw(edges)},parent: {parent},arm: {arm})=={answer}'
    if op == 'omitted':
        keep,sites,answer = args
        return f'return web_census_omitted(keep: {keep},sites: {raw(sites)})=={answer}'
    if op == 'compile':
        key,msg,fix,paths,which,answer = args
        prefix = f'let text={raw(msg)}\nlet code=web_census_compile_refusal(id: b"{key}",message: text,fix: {raw(fix)},paths: {raw(paths)})\n'
        if key == 'app-auth-required':
            return prefix+'if (code>>32)!=3: return false\n'+writer(
                'web_census_account(name: text.tail(as_u32(code)),edit dst: dst.as_mut_slice())',bytes.fromhex(answer))
        return prefix+f'return (code>>32)=={which} and web_census_equal(a: text.take(as_u32(code)),b: {raw(answer)})'
    if op == 'entries':
        data,dest,order = args
        indices = order.split(',') if order else []
        checks = ''.join(f' and ids[{i}]=={v}' for i,v in enumerate(indices))
        return f'var ids: FixedArray[u32,{max(1,len(indices))}]=fixed_new()\nreturn web_census_entries(data: {raw(data)},destination: {dest},edit order: ids.as_mut_slice())=={len(indices)}{checks}'
    if op == 'refuse':
        store,order = args
        indices = order.split(',')
        checks = ''.join(f' and ids[{i}]=={v}' for i,v in enumerate(indices))
        return f'var ids: FixedArray[u32,{len(indices)}]=fixed_new()\nreturn web_census_refuse(store: {raw(store)},edit order: ids.as_mut_slice())=={len(indices)}{checks}'
    raise ValueError(op)


def tests():
    groups = []
    for i,row in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        body = replay(row).replace('\n','\n\t')
        groups.append(f'pub fn test_web_census_{i}() -> bool:\n\t{body}\n')
    return '\n'.join(groups) + '\n' + Path('oracle/boundaries.lsrk').read_text() + '\n' + claim_tests() + '\n' + Path('oracle/issue_tests.lsrk').read_text() + '\n' + Path('oracle/audit_tests.lsrk').read_text()


def claim_tests():
    # Consume the lead's Rust view fixture. A length exclusion must not
    # change the underlying view selection. Test both extremes separately.
    import json
    lines=Path('../facts/oracle/vectors.jsonl').read_bytes().splitlines()
    views=[row for row in map(json.loads,lines) if row['op']=='view']
    assert views
    functions=[]
    for ordinal,row in enumerate(views):
        body=[]
        for field in ['nodes','regions','arms']:
            values=row[field]
            body.append(f'var {field}: FixedArray[u32,{len(values)}]=fixed_new()')
            body.extend(f'{field}[{i}]={v}' for i,v in enumerate(values) if v)
        n=len(row['nodes'])//2
        body.append(f'var buffer: FixedArray[u8,{n}]=fixed_new()')
        call='web_census_claims(nodes: nodes.as_slice(),regions: regions.as_slice(),arms: arms.as_slice(),'
        for dead in [0,1]:
            masks=bytes(1+2*dead if i in row['want'] else 2 for i in range(n))
            body.append(f'if {call}dead: {lit(bytes([dead]*n))},edit flags: buffer.as_mut_slice())!={n}: return false')
            body.append(f'if not buffer.as_slice().eq_at(0,{lit(masks)}): return false')
        body.append('return true')
        functions.append(f'pub fn test_web_census_claims_{ordinal}() -> bool:\n\t'+'\n\t'.join(body))
    return '\n'.join(functions)+'\n'
