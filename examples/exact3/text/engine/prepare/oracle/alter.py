"""Change a successful K result and require an observable difference upstream."""
import os
from pathlib import Path

changes = dict(
    te_prepare_bound='search.request=0; search.index=0;',
    te_prepare_discretionary='out_ret=!out_ret;',te_prepare_select='out_ret=0;',
    te_end_place='out_ret=2;', te_filter_break='out_ret=4;',
    te_prepare_forward='dst[0].prefix+=1.0;', te_prepare_backward='flags[0]^=1;',
    te_part_end='if cp==10 {out_ret=false;}',
    te_retained='out_ret^=1;', te_trim_first='out_ret=i;', te_trim_last='out_ret=end;',
    te_prepare_width='out_ret^=1;',te_prepare_byte='if byte==u32::MAX as u64 {out_ret=1;}',
    te_preparation_step='out_ret.detail^=1;',te_prepare_inline='out_ret=!out_ret;',
    te_prepare_tab='out_ret.interval_bits^=1<<48;',te_prepare_rare='out_ret=true;',
    te_prepare_header='out_ret=!out_ret;',te_prepare_exact_start='out_ret=0;',
    te_prepare_exact_check='out_ret=false;',te_prepare_exact_finish='out_ret=0;',
    te_prepare_offer='out_ret.width^=1;',te_prepare_base='out_ret^=1;',
    te_prepare_allowed='out_ret=!out_ret;',te_prepare_hang='out_ret=!out_ret;',
    te_prepare_span='out_ret.count=0;',te_prepare_glyph='if !advances.is_empty(){advances[0]+=1.0;}',
)

def library(run,scratch,expected,flags):
    assert set(changes)==expected, set(changes)^expected
    s=(scratch/'native/engine.rs').read_text()
    for name,change in changes.items():
        i=s.index('    Ok(out_ret)',s.index('pub fn '+name+'('))
        s=s[:i]+f'    static ALTER: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); if *ALTER.get_or_init(|| std::env::var("TE_ALTER").as_deref()==Ok("{name}")) {{ {change} }}\n'+s[i:]
    (scratch/'alter.rs').write_text(s)
    run('rustc','--crate-type=rlib','--crate-name','engine_k','--edition=2021','-O',
        '-L','native=.','-l','static=engine','alter.rs','-o','libalter.rlib')
    return {k:v.replace('libengine_k.rlib','libalter.rlib') for k,v in flags.items()}

def compare(run,commands,exe,root,expected,control):
    caught=[]
    for name in sorted(expected):
        trace=root/'trace.bin'
        trace.unlink(missing_ok=True)
        proc=run(exe,'te_prepare_trace',cwd=root,env=dict(os.environ,TE_BYPASS='',TE_ALTER=name),probe=True)
        commands[-1]=commands[-1].replace('&& ',f'&& TE_ALTER={name} ')
        if proc.returncode:
            assert 'te_prepare_trace ... FAILED' in proc.stdout and 'panicked at' in proc.stdout,proc.stdout[-1000:]
        elif trace.read_bytes()==control:
            print('unobserved result',name,flush=True)
            continue
        caught.append(name)
    assert set(caught)==expected,expected-set(caught)
    return caught
