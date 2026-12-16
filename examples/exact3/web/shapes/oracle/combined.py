"""Exercise the landed sibling ratchet with factory declarations in one K unit."""
import os,shutil,json
from pathlib import Path
from join import assemble

def library_unit(work,run):
    dest=work/'together'
    if dest.exists(): shutil.rmtree(dest)
    dest.mkdir()
    here=Path.cwd()
    try:
        os.chdir('..')
        # bindings/observe imports active/walk. Active's script writers
        # call the events byte helpers without an import declaration.
        joined={}
        needed={'chunks','controls','hooks','events','active','bindings','sanitize','shapes'}
        order=[row.split('\t')[0] for row in Path('GROUPS.tsv').read_text().splitlines()[1:]]
        groups=[name for name in order if name in needed]
        assert len(groups)==len(needed) and set(groups)==needed
        src=assemble(groups,dest,joined)
    finally:
        os.chdir(here)
    from markdown import source
    with src.open('a') as output:output.write('\n'+source(joined['sources']))
    assert src.read_text().count('fn base_scalar(')==1
    run(os.environ['LASER'],'build',src,'--release','--lean','--static-lib',dest/'libtogether.a','--emit-abi',dest)
    return dest,src

def combined(work,run):
    dest,src=library_unit(work,run)
    run(os.environ['LASER'],'build',src,'--release','--lean','--target=wasm32' ,'-o',dest/'together.wasm')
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
    rows=json.loads(Path('../bindings/oracle/queries.json').read_text())
    styles=sorted({(row[1],(row[4]>>1)&1) for row in rows if row[0]==0})
    (dest/'style.tsv').write_text(''.join(f'{id}\t{flag}\n' for id,flag in styles))
    shutil.copy('oracle/styles.rs',dest)
    shutil.copy('oracle/adapter/style.rs',dest)
    run('rustc','--edition=2021','-O',dest/'styles.rs','-L',dest,'-lstatic=together','-o',dest/'styles',
        env=dict(os.environ,BINDINGS=str(dest/'webjoined.rs')))
    count=int(run(dest/'styles'))
    # Use the stock scheme decisions recorded in the generated reference.
    url=Path('oracle/adapter/url.rs').read_text()
    for skip in [False,True]:
        program=(dest/'url_test.rs')
        source=url.replace('    let mut refusal', '    return false; let mut refusal',1) if skip else url
        program.write_text(Path('oracle/adapter/bridge.rs').read_text()+source+"""
fn main(){
    assert!(allowed("/site"));
    assert!(!allowed("//site"));
    assert!(!allowed("javascript:x"));
    assert!(allowed("TEL:123"));
}
""")
        run('rustc','--edition=2021','-O',program,'-L',dest,'-lstatic=together','-o',dest/'url_test',
            env=dict(os.environ,BINDINGS=str(dest/'webjoined.rs')))
        result=run(dest/'url_test',reject=skip)
        if skip:assert "assertion" in result

    style=dest/'style.rs'
    style.write_text(style.read_text().replace('    k::web_bindings_style','    return false; k::web_bindings_style'))
    run('rustc','--edition=2021','-O',dest/'styles.rs','-L',dest,'-lstatic=together','-o',dest/'skipped',
        env=dict(os.environ,BINDINGS=str(dest/'webjoined.rs')))
    assert 'assertion' in run(dest/'skipped',reject=True)
    shutil.copy('oracle/adapter/style.rs',dest)
    return dict(wasm=wasm,ratchets=int(run(dest/'combined')),style_ids=len(styles),
                style_printers=count,style_bypass_refused=True,url_bypass_refused=True)
