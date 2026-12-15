"""Use the Markdown port unchanged, as a separate library. Its adapter
converts Piece rows only. Leave all other web groups on their own readers."""
import os,sys
from pathlib import Path

def library(work,run):
    root=Path('../../markdown').resolve()
    dest=work/'k'
    dest.mkdir(exist_ok=True)
    names='offsets video unicode base block dest inline url segment style json atoms pieces reply wire values edit newline selection entry'.split()
    parts=[Path('vendor/base/text.lsrk').read_text()]
    for name in names:
        text=Path('vendor/markdown/md_'+name+'.lsrk').read_text()
        assert text==(root/(name+'.lsrk')).read_text()
        parts.append(text)
    source=dest/'md.lsrk'
    source.write_text('\n'.join(parts))
    run(os.environ['LASER'],'build',source,'--release','--lean','--static-lib',dest/'libmd.a','--emit-abi',dest)
    tree=work/'markdown-adapter'
    (tree/'markdown/src').mkdir(parents=True,exist_ok=True)
    env=dict(os.environ,D=str(work),R=os.environ['RUST_TREE'],OVERLAY=str(tree))
    run(sys.executable,'-B','oracle/adapter/install.py',cwd=root,env=env)
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','shapes_markdown',
        '-L','native='+str(dest),'-lstatic=md',tree/'markdown/src/lib.rs','-o',work/'libshapes_markdown.rlib',env=env)
