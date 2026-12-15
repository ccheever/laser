from pathlib import Path
import re

def build(run,laser,work,src,dev=False):
    # Specialize the history loan to K's native arena. Other slices
    # (caller inputs and outputs) have the same signature in both builds.
    code=src[:src.index('record FxEntry:')]+Path('types.lsrk').read_text()
    code+=Path('history.lsrk').read_text()+Path('commands.lsrk').read_text()
    code=code.replace('h: Slice[u32]', 'h: Arena[u32]')
    code=code.replace('@export_abi\n','').replace('pub fn ','fn ')
    code+=Path('owner.lsrk').read_text()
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
    assert src.count('arena_new(0)')==1
    (work/'limited.lsrk').write_text(src.replace('arena_new(0)','arena_new(320)'))
    run(laser,'build','limited.lsrk','--lean','--dev','--force-all-checks','--owner','FxStore','--emit-abi','limited')
    run('clang','-O0','-ffp-contract=off','-std=c11','-c','limited/limited.c','-o','limited_probe.o')
    (work/'limited_test.rs').write_text((work/'owner_test.rs').read_text().replace('store/store.rs','limited/limited.rs'))
    run('rustc','--edition=2021','limited_test.rs','-C','link-arg=limited_probe.o','-o','limited_test')
    run('./limited_test','limited')
