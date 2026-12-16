from pathlib import Path as P

def large(work,run):
    pre=P('oracle/boundary.rs').read_text().split('fn main(){')[0]
    pre=pre.replace('struct Session;', 'struct Session(usize);')
    pre=pre[:pre.index('        *work+=17;')]+'''        let start=bytes.len();
        bytes.resize(start+self.0,0x5a);
'''+pre[pre.index('        *work+=17;'):]
    pre+='#[allow(dead_code)] mod inspect_k {include!("abi/inspect.rs");}\n'
    pre+='impl CoreEngine {fn adapted(&self,options:CanonicalCoreOptions)->CanonicalCore {\n'
    text=pre+P('oracle/adapter/canonical.rs').read_text()+'}}\n'+P('oracle/large.rs').read_text()
    (work/'large.rs').write_text(text)
    vectors=P('oracle/large.tsv').read_text()
    (work/'large.tsv').write_text(vectors)
    run('rustc','--edition=2021','-O','large.rs','-L','abi','-lstatic=inspect',cwd=work)
    n=int(run(work/'large',cwd=work).splitlines()[-1])
    assert n==len(vectors.splitlines())-1 and n
    return n

def wrap(work,run):
    """The plan's work count at usize::MAX, with overflow checks off and on."""
    pre=P('oracle/boundary.rs').read_text().split('fn main(){')[0]
    assert pre.count('        *work+=17;')==1
    pre=pre.replace('        *work+=17;','        *work+=std::hint::black_box(usize::MAX);')
    pre+='#[allow(dead_code)] mod inspect_k {include!("abi/inspect.rs");}\n'
    pre+='impl CoreEngine {fn adapted(&self,options:CanonicalCoreOptions)->CanonicalCore {\n'
    (work/'wrap.rs').write_text(pre+P('oracle/adapter/canonical.rs').read_text()+'}}\n'+P('oracle/wrap.rs').read_text())
    counts={}
    for setting in ['off','on']:
        flags=['--cfg','checked'] if setting=='on' else []
        run('rustc','--edition=2021','-O','-C','overflow-checks='+setting,*flags,'wrap.rs','-L','abi','-lstatic=inspect','-o','wrap-'+setting,cwd=work)
        counts[setting]=int(run(work/('wrap-'+setting),cwd=work).splitlines()[-1])
        assert counts[setting]==8
    return counts
