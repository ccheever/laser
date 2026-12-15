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
    if op == 'one':
        count,text = args
        return writer(f'web_census_one_handler(count: {count}, edit dst: dst.as_mut_slice())',text.encode())
    if op == 'record':
        key,mask = args
        return f'return web_census_record({raw(key)})=={mask}'
    if op == 'handlers':
        events,count,total,msg = args
        return writer(f'web_census_handler_count(data: {raw(events)}, dead: b"", count: {count}, total: {total}, selected: 0, routed: false, cold: false, edit dst: dst.as_mut_slice())',bytes.fromhex(msg))
    if op == 'finish':
        events,live,mixed,settled,msg = args
        head = f'var marks: FixedArray[u8,{max(1,len(settled)//2)}]=fixed_new()\n'
        return head + writer(f'web_census_finish(data: {raw(events)}, live: {live}, mixed: {mixed}, edit settled: marks.as_mut_slice(), edit dst: dst.as_mut_slice())',bytes.fromhex(msg),f' and marks.as_slice().eq_at(0,{raw(settled)})')
    raise ValueError(op)


def tests():
    groups = []
    for i,row in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        body = replay(row).replace('\n','\n\t')
        groups.append(f'pub fn test_web_census_{i}() -> bool:\n\t{body}\n')
    return '\n'.join(groups) + '\n' + Path('oracle/boundaries.lsrk').read_text()
