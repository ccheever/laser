"""Check joined declarations before compiling and guard the observed ABI surface."""
from collections import Counter
import re

def joined(src):
    names=Counter(re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M))
    duplicates=[name for name,n in names.items() if n>1]
    assert not duplicates,duplicates
    frames=[]
    for fn in re.split(r'^(?:pub )?fn ',src,flags=re.M):
        locals_=re.findall(r'\b(?:let|var) +\w+: *FixedArray\[([ufi]\d+), *(\d+)\]',fn)
        frames.append(sum(int(t[1:])//8*int(n) for t,n in locals_))
    assert max(frames)<65536
    return dict(declarations=len(names),max_numeric_locals_bytes=max(frames),
                signed_slices=src.count('Slice[i64]'),
                dynamic_eq_at=len(re.findall(r'\.eq_at\([^,\n]+,\s*(?!\s|b")',src)))

def bypass(work,run,report):
    """Inject one early return at a time into throwaway copies of the bindings."""
    from pathlib import Path
    counts=report['skipped_entries_refused']={}
    for lib,binding,test,pattern in [
        ('ao','abi/ao.rs','bypass',r'^pub fn (ao_\w+)\(.*\{'),
        ('queue','qabi/queue.rs','owner',r'^    pub fn r#(\w+)\(.*\{')
    ]:
        src=(work/binding).read_text()
        names=re.findall(pattern,src,re.M)
        assert names
        def seed(m):
            return m[0]+'\n if std::env::args().nth(1).as_deref()==Some("'+m[1]+'") {return Ok(Default::default())}'
        (work/'faulted.rs').write_text(re.sub(pattern,seed,src,flags=re.M))
        driver=Path('oracle',test+'.rs').read_text().replace(binding,'faulted.rs')
        if lib=='ao': assert set(names)==set(re.findall(r'expect!\(\s*(ao_\w+)',driver))
        (work/'negative.rs').write_text(driver)
        run(['rustc','--edition=2021','negative.rs','-Lnative=.','-lstatic='+lib])
        run([work/'negative'])
        for name in names:
            out=run([work/'negative',name],negative=True)
            if lib=='ao': assert out.strip()=='detected '+name
        counts[lib]=names
