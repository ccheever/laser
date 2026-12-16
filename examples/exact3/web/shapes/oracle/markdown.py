"""Use the Markdown port unchanged, in the joined web library. Its adapter
converts Piece rows only. Leave all other web groups on their own readers."""
import os,sys
from pathlib import Path

def source(joined=()):
    root=Path('../../markdown').resolve()
    names='offsets video unicode base block dest inline url segment style json atoms pieces reply wire values edit newline selection stream entry fields'.split()
    # Active already contributes a subset of Markdown. Skip a module
    # only when the joiner consumed the very same dependency bytes.
    staged={(Path('..')/p).read_bytes() for p in joined if '/vendor/markdown/' in p}
    parts=[]
    for name in names:
        text=Path('vendor/markdown/md_'+name+'.lsrk').read_text()
        assert text==(root/(name+'.lsrk')).read_text()
        if text.encode() not in staged:
            parts.append(text.expandtabs(2))
    return '\n'.join(parts)

def library(work,run):
    root=Path('../../markdown').resolve()
    dest=work/'k'
    dest.mkdir(exist_ok=True)
    # The Markdown adapter now includes both wide-address entry points.
    # Use the dependency's own assembly recipe and link its two K archives.
    for name in ['mw','mx']:
        src=dest/(name+'.lsrk')
        code='import sys; sys.path.insert(0, "oracle"); from widen import joined_wide; print(joined_wide('+repr(name)+'))'
        src.write_text(run(sys.executable,'-B','-c',code,cwd=root))
        run(os.environ['LASER'],'build',src,'--release','--lean','--emit-abi',dest,
            '--static-lib',dest/('lib'+name+'.a'))
    # The sibling adapter includes k/md.rs. Resolve those functions in
    # the same native library that supplies the web ABI.
    (dest/'md.rs').write_bytes((work/'together/webjoined.rs').read_bytes())
    tree=work/'markdown-adapter'
    (tree/'markdown/src').mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,D=str(work),R=os.environ['RUST_TREE'],OVERLAY=str(tree))
    run(sys.executable,'-B','oracle/adapter/install.py',cwd=root,env=env)
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','shapes_markdown',
        tree/'markdown/src/lib.rs','-L','native='+str(dest),'-o',work/'libshapes_markdown.rlib',env=env)
