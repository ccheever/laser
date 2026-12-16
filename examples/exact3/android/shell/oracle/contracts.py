"""Extra public operations that the original Cargo tests do not call directly."""
import os
from pathlib import Path
from controls import public_substitutions
from adapter.overlay import traced_bindings, replace, require_calls

def public_contract(work,run,args):
    root=Path(os.environ['RUST_TREE'])/'android/shell/src'
    abi=work/'abi'
    (abi/'public-register.rs').write_bytes(Path('oracle/adapter/register.rs').read_bytes())
    (abi/'traced.rs').write_text(traced_bindings(work))
    view=replace((root/'view.rs').read_text(),'impl Insets {','#[derive(Clone, Copy, Debug, PartialEq)]','')
    view=view[:view.index('pub(crate) fn valid_extent')]+Path('oracle/adapter/view.rs').read_text()
    (abi/'public-view.rs').write_text(view)
    clock=Path('oracle/adapter/clock.rs').read_text()
    stamp=clock[clock.index('fn stamp_ns('):].split('\n}')[0]+'\n}\n'
    # Include the public clock type and its trait implementations, as well
    # as the conversion helper, without linking host-only clock reads.
    (abi/'stamp.rs').write_text(stamp)
    host_cfg='#[cfg(any(target_os = "android", target_os = "linux"))]\n'
    def with_host(source):
        return 'use crate::host as rustix;\n'+source.split('#[cfg(test)]')[0].replace(host_cfg,'')
    (abi/'public-clock.rs').write_text(with_host(clock))
    (abi/'reference-clock.rs').write_text(with_host((root/'clock.rs').read_text()))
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
    require_calls(rows,{'ash_derive','ash_extent','ash_union','ash_clock_request','ash_clock','ash_negative','ash_wall','ash_nanos','ash_pad','ash_pad_path','ash_pad_link','ash_pad_next','ash_pad_words'})
    _,changed=probe('changed')
    require_calls(changed,{'ash_derive','ash_extent','ash_union','ash_clock_request','ash_clock','ash_negative','ash_wall','ash_nanos','ash_register'})
    view,*sizes=data.splitlines()
    assert view.startswith('views ') and int(view.split()[1])==1_000_000
    counts=list(map(int,sizes))
    assert counts
    controls=public_substitutions(work,run,args,root)
    profiles=[]
    for overflow in ('yes','no'):
        for debug in ('yes','no'):
            run('rustc','--edition=2021','-O','-Coverflow-checks='+overflow,
                '-Cdebug-assertions='+debug,'oracle/profiles.rs','-L',work,
                '-lstatic=ash','-o',work/'profiles')
            observed=run(work/'profiles').strip()
            assert observed==f"checked={overflow=='yes'} debug={debug=='yes'}".lower(),observed
            profiles.append(observed)
    return dict(profiles=profiles,stock_substitutions=controls,view_cases_per_entry=int(view.split()[1]),bindings=sorted({fn for _,fn in rows}),descending_devices=counts,
                stock_union_bypass='refused',changed_union_result='propagated',
                changed_bindings=sorted({fn for _,fn in changed}),
                clock_debug='compared',clock_overflow='values and panic texts compared',pad_overflow='compared')
