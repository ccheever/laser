"""Run each generated adapter with early-return and stale-answer faults."""
from pathlib import Path
import os,re

def audit(work,run):
    from native import instrument
    text=instrument((work/'abi/world.rs').read_text())
    entries=re.findall(r'^pub fn (aw_\w+)\((.*?)\) -> Result<',text,re.M)
    names={name for name,_ in entries}
    assert len(names)==len(entries)>0
    def argument(param):
        ty=param.split(': ')[1]
        if ty.startswith('&mut ['): return '&mut [Default::default();512]'
        if ty.startswith('&['): return '&[]'
        if ty.startswith('&mut '): return '&mut Default::default()'
        if ty.startswith('&'): return '&Default::default()'
        return 'Default::default()'
    # Change one scalar of the return just below the generated wrapper.
    # For each entry restore its ordinary result after the call in a third
    # arm. All three calls get fresh loans. The trace alone cannot detect
    # the third arm. This tests transport, not handwritten callers.
    fields=dict(re.findall(r'pub struct (\w+) \{\n    pub (\w+: \w+),',text))
    returns=dict(re.findall(r'^pub fn (aw_\w+)\(.*?\) -> Result<(\w+),',text,re.M))
    code=['static MODE:std::sync::atomic::AtomicU8=std::sync::atomic::AtomicU8::new(0);',
          'fn main() { use std::sync::atomic::Ordering::Relaxed;']
    for name,params in entries:
        args=','.join(argument(p) for p in params.split(', ') if p)
        call=f'{name}({args}).expect("{name}")'
        code.append(f'''    MODE.store(0,Relaxed);
    let ordinary={call};
    if std::env::args().len()==1 {{
        MODE.store(1,Relaxed);
        let changed={call};
        assert_ne!(ordinary,changed,"{name} ignored change");
        MODE.store(2,Relaxed);
        let stale={call};
        assert_eq!(ordinary,stale,"{name} did not replay");
        assert_ne!(changed,stale,"{name} accepted replay");
        println!("rejected {name}");
    }}''')
        ty=returns[name]
        field='out_ret'
        while ty in fields:
            member,ty=fields[ty].split(': ')
            field+='.'+member
        if ty=='bool': altered='!'+field
        elif ty in ('f32','f64'): altered=f'{ty}::from_bits({field}.to_bits()^1)'
        else: altered=field+'^1'
        marker=f'    aw_observed("{name}");'
        assert text.count(marker)==1
        text=text.replace(marker,f'''    let original=out_ret;
    let mode=crate::MODE.load(std::sync::atomic::Ordering::Relaxed);
    if mode!=0 {{ {field}={altered}; }}
{marker}
    if mode==2 {{ return Ok(original); }}''')
    # A successful dummy result alone must never qualify as a K observation.
    text,n=re.subn(r'^pub fn aw_.*? \{$',lambda m:m[0]+'''
    if std::env::args().len()>1 {return Ok(Default::default());}''',text,flags=re.M)
    assert n==len(names)
    (work/'bypass.rs').write_text(text+'\n'+'\n'.join(code)+'\n}\n')
    run('rustc','--edition=2021','-O','bypass.rs','-L','.','-l','static=world','-o','bypass')
    hits=work/'bypass.hits'
    def missing(*args):
        hits.unlink(missing_ok=True)
        os.environ['AW_TRACE']=str(hits)
        try:
            output=run('./bypass',*args)
            if not args: assert set(re.findall(r'^rejected (aw_\w+)$',output,re.M))==names
        finally: del os.environ['AW_TRACE']
        rows=hits.read_text().splitlines() if hits.exists() else []
        return names-{row.split('\t')[-1] for row in rows}
    absent=missing()
    assert not absent,absent
    skipped=missing('return-early')
    assert skipped==names
    return dict(successful=len(names),stale_returns_rejected=len(names),early_returns_rejected=len(skipped),symbols=sorted(names))
