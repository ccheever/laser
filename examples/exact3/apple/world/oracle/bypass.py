"""Run each generated adapter once normally and once with an early success."""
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
        if ty.startswith('&mut ['): return '&mut [0;512]'
        if ty.startswith('&['): return '&[]'
        if ty.startswith('&mut '): return '&mut Default::default()'
        if ty.startswith('&'): return '&Default::default()'
        return 'Default::default()'
    code=['fn main() {']
    for name,params in entries:
        args=','.join(argument(p) for p in params.split(', ') if p)
        code.append(f'    {name}({args}).expect("{name}");')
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
        try: run('./bypass',*args)
        finally: del os.environ['AW_TRACE']
        rows=hits.read_text().splitlines() if hits.exists() else []
        return names-{row.split('\t')[-1] for row in rows}
    absent=missing()
    assert not absent,absent
    skipped=missing('return-early')
    assert skipped==names
    return dict(successful=len(names),early_returns_rejected=len(skipped),symbols=sorted(names))
