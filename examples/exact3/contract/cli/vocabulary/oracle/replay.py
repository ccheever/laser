import re, random, shutil
from pathlib import Path

def guides(root, work, rust, run, capture):
    src = rust/'contract/cli/src/vocab/recipes.rs'
    keys = re.findall(r'\("([^"]+)", "[^"]+"\)',src.read_text())
    keys += ['','/every.md','x/y/grouped-form.md','tests.md','tabs.md.md','tabs/','é.md']
    rng = random.Random(1116)
    keys += [''.join(rng.choices('a_/.πmd', k=rng.randrange(20))) for i in range(10)]
    (work/'more').write_text('\n'.join(keys)+'\n')
    shutil.copy(root/'oracle/guides.rs',work)
    run(2,'rustc','--edition=2021','-O','guides.rs')
    vectors=run(2,'./guides')
    path=root/'oracle/guides.tsv'
    if capture: path.write_text(vectors)
    assert vectors==path.read_text()
    return vectors

def replay(vectors,lit):
    cases=[]
    for i,line in enumerate(vectors.splitlines()):
        kind,key,value,size=line.split('\t')
        data=bytes.fromhex(value)
        n=len(data)
        assert n==int(size)
        args='name: '+lit(key)+', ' if key or kind not in ['concepts','functions','card'] else ''
        if n>4096:
            buf=f"""var buf: Arena[u8]=arena_new({n})
\tfor i in 0..<{n}:
\t\tif not buf.push(0): return false"""
        else:
            buf=f'var buf: FixedArray[u8,{max(1,n)}]=fixed_new()'
        cases.append(f"""pub fn test_cli_{kind}_{i}() -> bool:
\tfacets fuel
\t{buf}
\tif cli_{kind}({args}edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false
\treturn buf.as_slice().eq_at(0,{lit(data.decode())})
""")
    return '\n'.join(cases)
