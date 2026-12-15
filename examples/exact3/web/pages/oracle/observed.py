from pathlib import Path

def vectors(literal):
    lines=Path('oracle/observed.tsv').read_text().splitlines()
    tests=[]
    def raw(s): return literal(bytes.fromhex(s))
    for i,row in enumerate(lines):
        op,*a,want=row.split(' ')
        tests.append(f'pub fn test_web_pages_observed_{i}() -> bool:')
        if op in ['helper','file','redirect']:
            count=len(want)//2
            tests.append(f'\tvar buf: FixedArray[u8,{max(1,count)}]=fixed_new()')
            if op=='helper':
                prefix=f'web_head_emit(enabled: {a[0]}, fragment: {a[1]}, split: {a[2]}, title: {raw(a[3])}'
            elif op=='file':
                prefix=f'web_static_pages_read(url: {raw(a[0])}'
            else:
                prefix=f'web_pages_redirect(pattern: {raw(a[0])}'
            tests.append(f'\tlet n={prefix}, edit dst: buf.as_mut_slice())')
            tests.append(f'\treturn n=={count}'+(f' and buf.as_slice().eq_at(0,{raw(want)})' if count else ''))
            continue
        if op=='limit': args=f'present: {a[0]}, unsigned: {a[1]}, value: {a[2]}'
        elif op=='candidate': args=f'router: {a[1]}, selected: {a[0]}, build: {a[2]}, pattern: {raw(a[3])}, pages: {raw(a[4])}'
        elif op=='enabled': args=f'nodes: {raw(a[0])}, head: {a[1]}'
        elif op=='name': args=raw(a[0])
        elif op=='host': args=f'present: {a[0]}, value: {raw(a[1])}'
        elif op=='static': args=f'build: {a[0]}, pages: {raw(a[1])}'
        else: raise ValueError(row)
        tests.append(f'\treturn web_pages_{op}({args})== {want}')
    return '\n'.join(tests)
