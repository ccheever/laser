def compare(tree,root,work,run,n):
    lines=(tree/'contract/lower/src/nodes.rs').read_text().splitlines()
    def block(a,b): return '\n'.join(lines[a-1:b])
    rust=(work/'bind.rs').read_text().split('fn inputs()')[0]
    h=(root/'oracle/generated.rs').read_text()
    layout=block(1219,1232).split('a.name.as_str(),')[1].split(')')[0]
    inline=block(304,305).strip().removeprefix('if ')
    assert inline.startswith('matches!') and 'parent_tag' in inline
    h=h.replace('// PERCENT',block(268,277)).replace('// CHOICES',block(786,793)).replace('/* LAYOUT */',layout).replace('/* INLINE */',inline)
    (work/'generated.rs').write_text(rust+h)
    run('gen_build','rustc','--edition=2021','-O','generated.rs','-L','.','-lstatic=elements')
    count,invalid=map(int,run('gen_run','./generated',str(n)).split())
    assert count==n and invalid>0 and invalid<count
    return dict(seed='0x5eed1234',cases=count,invalid_utf8=invalid,
                operations=['resolve','attach','style_rows','inline','percent','nested_percent'])
