from pathlib import Path

def literal(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in data)+'"'

def tests(rows):
    parts = [Path('oracle/replay.lsrk').read_text()]
    for i, (tag,*args) in enumerate(rows):
        lines = ['@export_abi', f'pub fn test_web_records_{tag}_{i}() -> bool:', '\tfacets no_gc, fuel']
        def check(condition):
            lines.append(f'\tif {condition}: return false')
        def compare(call,expected):
            n = len(expected.encode())
            check(call+'!='+str(n))
            check(f'not buf.as_slice().eq_at(0,{literal(expected)})')
        dst = 'edit dst: buf.as_mut_slice())'
        if tag!='lines':
            lines.append('\tvar buf: FixedArray[u8,4096]=fixed_new()')
        q=literal
        if tag=='key':
            raw,expected=args
            compare(f'web_records_key(path: {q(raw)}, windows: false, '+dst,expected)
        elif tag=='lines':
            text,spans=args
            check(f'not web_records_check_lines(text: {q(text)}, cases: {q(bytes(x for row in spans for x in row))})')
        elif tag=='diagnostic':
            code,ident,title,msg,fix,expected=args
            for flag,val in [('true',title),('false',ident)]:
                compare(f'web_records_catalog(tag: {code}, title: {flag}, '+dst,val)
            compare(f'web_records_diagnostic(tag: {code},msg: {q(msg)},fix: {q(fix)},'+dst,expected)
        elif tag=='usage':
            msg,version,expected=args
            compare(f'web_usage(msg: {q(msg)},version: {q(version)},'+dst,expected)
        elif tag=='refusal':
            msg,expected=args
            compare(f'web_records_build_refusal(msg: {q(msg)},'+dst,expected)
        elif tag=='compiler':
            phase,ident,msg,explicit,expected=args
            path='app/other' if explicit else 'app/entry'
            compare(f'web_records_compiler_file(has_file: {str(explicit).lower()},file: b"app/other",entry: b"app/entry",'+dst,path)
            lines.append('\tvar name: FixedArray[u8,32]=fixed_new()')
            text=q('ab\n🐦é\nc')
            compare(f'web_records_compiler_refusal(pass: {q(phase)},id: {q(ident)},msg: {q(msg)},app: b"app",file: {q(path)},bytes: {text},read_ok: {str(not explicit).lower()},line: 2,col: 3,stop: 7,edit name: name.as_mut_slice(),'+dst,expected)
        else:
            raise ValueError(tag)
        lines.append('\treturn true')
        parts.append('\n'.join(lines))
    return '\n'.join(parts)+'\n'
