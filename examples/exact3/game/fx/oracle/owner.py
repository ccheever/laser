from pathlib import Path
import re

def build(run,laser,work,src):
    # Specialize the history loan to K's native arena. Other slices
    # (caller inputs and outputs) have the same signature in both builds.
    code=src[:src.index('record FxEntry:')]+Path('types.lsrk').read_text()
    code+=Path('history.lsrk').read_text()+Path('commands.lsrk').read_text()
    code=code.replace('h: Slice[u32]', 'h: Arena[u32]')
    code=code.replace('@export_abi\n','').replace('pub fn ','fn ')
    code+=Path('owner.lsrk').read_text()
    (work/'store.lsrk').write_text(code)
    run(laser,'build','store.lsrk','--lean','--release','--owner','FxStore','--emit-abi','store')
