from pathlib import Path
import os


def harvest(work,run,mode):
    tree=Path(os.environ['RUST_TREE'])/'web'
    leaf=work/'leaf.rs'
    parts=[]
    for path,name in [('events','replace_once'),('routes','select_template'),('native_route','authored_name')]:
        s=(tree/'src'/(path+'.rs')).read_text()
        start=s.index('fn '+name+'(')
        parts.append(s[start:s.index('\n}',start)+2])
    leaf.write_text('\n'.join(parts))
    os.environ.update(LEAVES=str(leaf),HEAD_JS=str(tree/'src/head.js'),STATIC_TEST=str(tree/'tests/static_data_pages.rs'))
    run('rustc','--edition=2021','oracle/fragment.rs','-o',work/'fragment')
    data=run(work/'fragment')
    path=Path('oracle/fragment.tsv')
    if mode=='harvest':
        path.write_text(data)
    assert path.read_text()==data


def vectors(literal):
    tests=[]
    for i,line in enumerate(Path('oracle/fragment.tsv').read_text().splitlines()):
        kind,*args=line.split(' ')
        def raw(v):
            return literal(bytes.fromhex(v))
        n=-3 if args[-1]=='-' else len(args[-1])//2
        want=args[-1]
        if kind=='emit':
            f=f'web_head_emit(enabled: true, fragment: false, split: {args[0]}, title: {raw(args[1])}, edit dst: buf.as_mut_slice())'
        elif kind=='patch':
            f=f'web_pages_patch(enabled: {args[0]}, fragment: false, template: {raw(args[1])}, edit dst: buf.as_mut_slice())'
        elif kind=='file':
            f=f'web_static_pages_read(url: {raw(args[0])}, edit dst: buf.as_mut_slice())'
        else:
            f=f'web_pages_{kind}({raw(args[0])})'
            if kind=='cold': n=int(want)
        tests.append(f'pub fn test_web_pages_{kind}_{i}() -> bool:')
        if kind in ['cold','name']:
            tests.append(f'\treturn {f}=={n}')
            continue
        tests.append(f'\tvar buf: FixedArray[u8,{max(1,n)}]=fixed_new()')
        tests.append(f'\tlet n={f}')
        check=f'n=={n}'
        if n>0: check+=' and buf.as_slice().eq_at(0,'+raw(want)+')'
        tests.append('\treturn '+check)
    return '\n'.join(tests)
