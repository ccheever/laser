"""Compile the installed header adapter with the real SlotId and view ABI."""
from run import work, rust, abi, run, P
import sys

def inputs(meter=False):
    slot=(rust/'engine/core/src/slot.rs').read_text()
    lo=slot.rindex('#[derive(',0,slot.index('pub struct SlotId'))
    slot=slot[lo:slot.index('\n}',lo)+2]
    services=P('oracle/adapter/services.rs').read_text().split('pub(super) struct Loans')[0]
    services=services.replace('publish_k::view::host','publish_view::host')
    source='mod exact_core {\n'+slot+'\n}\nmod state {\nuse super::exact_core;\n'+services
    source+=P('oracle/adapter/headers.rs').read_text()+'\n}\n'
    name='view'
    folder=abi
    if meter and sys.platform=='darwin':
        name='header_meter'
        folder=work
        out=work/'libheader_meter.a'
        run('llvm-objcopy','--redefine-sym','_malloc=_ce_count_malloc',
            '--redefine-sym','_realloc=_ce_count_realloc',abi/'libview.a',out)
        symbols=run('nm','-u',out).split()
        assert all('_ce_count_'+f in symbols and '_'+f not in symbols for f in ['malloc','realloc'])
        source+=P('oracle/memory.rs').read_text().split('fn spill_control')[0]
    lib=work/'libpublish_view.rlib'
    run('rustc','--edition=2021','-O','-Awarnings','--crate-type=rlib','--crate-name=publish_view',
        abi/'view.rs','-L',folder,'-lstatic='+name,'-o',lib)
    return source,['--extern','publish_view='+str(lib)]
