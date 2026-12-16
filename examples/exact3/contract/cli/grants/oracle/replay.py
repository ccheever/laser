"""Generate typed K cases from the independent Rust transcripts."""
from pathlib import Path


def literal(s):
    if isinstance(s,str):
        s=bytes.fromhex(s)
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in s)+'"'


bodies={k:[Path(k+'_test.in').read_text()] for k in ('keys','escape','literals','collect')}
for i,row in enumerate(Path('readers.tsv').read_text().splitlines()):
    kind,*parts,expected=row.split('\t')
    data=b''
    want=-2
    if kind=='k':
        module='keys'
        src,spans,line=parts
        spans=bytes(map(int,spans.split(','))) if spans else b''
        call=f'cli_verify_keys(src: {literal(src)}, spans: {literal(spans)}, line: {literal(line)}'
        if expected!='-':
            items=expected.split(',') if expected else []
            want=2*len(items)
            for x in items:
                value=bytes.fromhex(x)
                data+=bytes([len(value)])+value
    else:
        ts,src=parts
        module,fn=('literals','lits') if kind=='l' else ('escape','escape')
        call=f'cli_verify_{fn}(src: {literal(src)}, ts: {"true" if ts=="1" else "false"}'
        if expected!='-' and kind=='e':
            data=bytes.fromhex(expected)
            want=len(data)
        elif expected!='-':
            items=expected.split(',') if expected else []
            want=4*len(items)
            for x in items:
                joined,grant,text=x.split(':')
                value=bytes.fromhex(text)
                data+=bytes([len(value),int(joined),int(grant)])+value
    bodies[module].append(f'''pub fn test_cli_{module}_{i}() -> bool:
	facets no_gc, fuel
	return {call}, want: {want}, data: {literal(data)})
''')

bodies['collect'].extend(t.replace('test_cli_literals_', 'test_cli_collect_').replace('cli_verify_lits(', 'cli_collect_case(') for t in bodies['literals'][1:])

for module,body in bodies.items():
    Path(module+'_test.lsrk').write_text('\n'.join(body))
for name in ('keywords','tokens'):
    Path(name+'_test.lsrk').write_text(Path('literals_test.lsrk').read_text())
