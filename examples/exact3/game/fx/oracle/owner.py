from pathlib import Path
import re

def build(run,laser,work,src,dev=False):
    # Specialize the history loan to K's native arena. Other slices
    # (caller inputs and outputs) have the same signature in both builds.
    code=src[:src.index('record FxEntry:')]+Path('types.lsrk').read_text()
    code+=Path('history.lsrk').read_text()+Path('commands.lsrk').read_text()
    code+=Path('builders.lsrk').read_text()+Path('look.lsrk').read_text()
    code=code.replace('h: Slice[u32]', 'h: Arena[u32]')
    code=code.replace('@export_abi\n','').replace('pub fn ','fn ')
    imports,body=Path('owner.lsrk').read_text().split('\n',1)
    (work/'table_row.lsrk').write_bytes(Path('table_row.lsrk').read_bytes())
    code=imports+'\n'+code+body
    (work/'store.lsrk').write_text(code)
    flags=['--dev','--force-all-checks'] if dev else ['--release']
    run(laser,'build','store.lsrk','--lean',*flags,'--owner','FxStore','--emit-abi','store')

def probe(run,root,work,laser):
    import shutil
    shutil.copy(root/'oracle/owner_test.rs',work)
    shutil.copy(root/'oracle/vectors/boundary.bin',work)
    run('clang','-O0','-ffp-contract=off','-std=c11','-c','store/store.c','-o','owner_probe.o')
    run('rustc','--edition=2021','owner_test.rs','-C','link-arg=owner_probe.o','-o','owner_test')
    run('./owner_test')

    # The same K owner with a test-only 80-word allocation budget.
    src=(work/'store.lsrk').read_text()
    assert src.count('arena_new(0)')==3
    for name,row_bytes,payload_bytes in [('limited',64,400),('row_limit',32,768)]:
        # Force failure once partway through a packet, and once after a whole
        # packet, when the row descriptor itself cannot be published.
        limited=src.replace('Arena[u32]=arena_new(0)','Arena[u32]=arena_new(320)')
        limited=limited.replace('Arena[FxTableRow]=arena_new(0)',f'Arena[FxTableRow]=arena_new({row_bytes})')
        limited=limited.replace('Arena[u8]=arena_new(0)',f'Arena[u8]=arena_new({payload_bytes})')
        assert 'arena_new(0)' not in limited
        (work/(name+'.lsrk')).write_text(limited)
        run(laser,'build',name+'.lsrk','--lean','--dev','--force-all-checks','--owner','FxStore','--emit-abi',name)
        run('clang','-O0','-ffp-contract=off','-std=c11','-c',f'{name}/{name}.c','-o','limited_probe.o')
        (work/'limited_test.rs').write_text((work/'owner_test.rs').read_text().replace('store/store.rs',f'{name}/{name}.rs'))
        run('rustc','--edition=2021','limited_test.rs','-C','link-arg=limited_probe.o','-o','limited_test')
        run('./limited_test','limited')
