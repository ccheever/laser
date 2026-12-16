"""Extra public operations that the original Cargo tests do not call directly."""
import os
from pathlib import Path
from adapter.overlay import traced_bindings, replace, require_calls

def public_contract(work,run,args):
    root=Path(os.environ['RUST_TREE'])/'android/shell/src'
    abi=work/'abi'
    (abi/'traced.rs').write_text(traced_bindings(work))
    view=replace((root/'view.rs').read_text(),'impl Insets {','#[derive(Clone, Copy, Debug, PartialEq)]','')
    view=view[:view.index('pub(crate) fn valid_extent')]+Path('oracle/adapter/view.rs').read_text()
    (abi/'public-view.rs').write_text(view)
    clock=Path('oracle/adapter/clock.rs').read_text()
    stamp=clock[clock.index('fn stamp_ns('):].split('\n}')[0]+'\n}\n'
    # Include the public clock type and its trait implementations, as well
    # as the conversion helper, without linking host-only clock reads.
    (abi/'public-clock.rs').write_text(clock.split('#[cfg(')[0]+stamp)
    clock=(root/'clock.rs').read_text()
    expr=clock.split('let stamp = rustix::time::clock_gettime(clock);')[1].split('\n}')[0]
    (abi/'stock-clock.rs').write_text('''struct Stamp { tv_sec: i64, tv_nsec: i64 }
fn stock_time(tv_sec:i64, tv_nsec:i64)->u64 {
    let stamp=Stamp{tv_sec,tv_nsec};
'''+expr+'\n}\n')
    os.environ['ASH_ABI']=str(abi)
    run(*args,'-Coverflow-checks=yes','oracle/public.rs','-L',work,'-lstatic=ash','-o',work/'public')
    def probe(mode):
        trace=work/(mode+'.calls')
        os.environ['ASH_CALLS']=str(trace)
        try:
            data=run(work/'public',mode)
        finally:
            del os.environ['ASH_CALLS']
        rows=trace.read_text().splitlines() if trace.exists() else []
        return data,[row.rsplit('\t',1) for row in rows]
    _,negative=probe('bypass')
    try:
        require_calls(negative,{'ash_union'})
    except ValueError:
        pass
    else:
        raise AssertionError('accepted stock-only union')
    data,rows=probe('public')
    require_calls(rows,{'ash_union','ash_clock','ash_negative','ash_wall','ash_nanos','ash_pad','ash_pad_path'})
    _,changed=probe('changed')
    require_calls(changed,{'ash_union','ash_clock','ash_negative','ash_wall','ash_nanos','ash_register'})
    counts=list(map(int,data.splitlines()))
    assert counts
    return dict(bindings=sorted({fn for _,fn in rows}),descending_devices=counts,
                stock_union_bypass='refused',changed_union_result='propagated',
                changed_bindings=sorted({fn for _,fn in changed}),
                clock_debug='compared',clock_overflow='values and panic texts compared',pad_overflow='compared')
