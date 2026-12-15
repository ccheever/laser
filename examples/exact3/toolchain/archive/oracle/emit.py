def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'

def check_case(row):
    k,*args=row
    yes=str(args[-1]).lower()
    if k=='parts':
        u,ids=args
        return f'return xtc_test_parts(usage: {u},expected: {lit(ids)})'
    if k=='directory':
        name,state,ops,seen=args
        return f'return xtc_test_directory(name: {lit(name)},state: {state},ops: {lit(ops)},seen: {yes})'
    if k=='entry':
        c,t,value=args
        return f'return xtc_test_entry(c: {c},target: {lit(t)},expected: {lit(value)})'
    if k=='path':
        return f'return xtc_archive_safe(name: {lit(args[0])})=={yes}'
    if k=='hex':
        return f'return xtc_archive_hex(s: {lit(args[0])},n: {args[1]})=={yes}'
    if k=='mode':
        leaf,target,mode,expected=args
        return f'return xtc_archive_executable(path: {lit(bytes.fromhex(leaf))},target: {lit(target)},mode: {mode},unix: true)=={yes}'
    if k=='digest':
        raw,digest=args
        return f'return xtc_test_archive_digest(data: {lit(bytes.fromhex(raw))},expected: {lit(digest)})'
    assert k=='limit'
    raw,limit,zipped,reason=args
    return (f'return xtc_test_archive_limit(raw: {lit(bytes.fromhex(raw))},limit: {limit},'
            f'zipped: {lit(bytes.fromhex(zipped))},expected: {lit(reason)})')
