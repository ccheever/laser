"""Exercise the landed sibling ratchet with factory declarations in one K unit."""
import os,shutil
from pathlib import Path
from join import assemble

def combined(work,run):
    dest=work/'together'
    if dest.exists(): shutil.rmtree(dest)
    dest.mkdir()
    here=Path.cwd()
    try:
        os.chdir('..')
        src=assemble(['shapes'],dest,{})
    finally:
        os.chdir(here)
    # The chunks unit currently relies on a source join for its two records.
    # Bind these explicitly without pulling in the unrelated policy builder.
    text=src.read_text().replace('from "types.lsrk" import WebSpan',
        'from "types.lsrk" import WebSpan, WebChunkRatchetError, WebFunctionSpan')
    at=text.index('\n\n')
    text=text[:at]+'\n'+Path('../chunks/chunk_api.lsrk').read_text()+text[at:]
    src.write_text(text)
    run(os.environ['LASER'],'build',src,'--release','--lean','--static-lib',dest/'libtogether.a','--emit-abi',dest)
    run(os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32','-o',dest/'together.wasm')
    wasm=int(run('node','oracle/wasm.mjs',dest/'together.wasm'))
    rust=(Path(os.environ['RUST_TREE'])/'web/src/chunk_api.rs').read_text()
    i=rust.index('pub const CONTEXT')
    j=rust.index('pub fn check_chunk_ratchets(')
    adapter=rust[j:rust.index('{',j)+1].replace('fn check_chunk_ratchets','fn linked')
    (dest/'ratchets.rs').write_text(rust[i:]+'\n'+adapter+'\n'+Path('../chunks/oracle/adapter/ratchets.rs').read_text())
    for p in ['adapter/bridge.rs','adapter/decode.rs','combined.rs','vectors.tsv']:
        shutil.copy(Path('oracle')/p,dest)
    run('rustc','--edition=2021','-O',dest/'combined.rs','-L',dest,'-lstatic=together','-o',dest/'combined',
        env=dict(os.environ,BINDINGS=str(dest/'webjoined.rs')))
    return dict(wasm=wasm,ratchets=int(run(dest/'combined')))
