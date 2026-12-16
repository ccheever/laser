"""Controls for R9: the check must fail when an adapter skips K.

Two kinds, both run on the adapter vectors in the scratch overlay:
* per K export: that export returns early with a default value;
* per public adapter entry: every K call made while that entry runs
  returns a default value. An entry that computes its answer in Rust,
  with or without calling K, gives the same vectors and is not refused.
Every entry must reach K on the vectors or be listed, with its reason,
in oracle/entries.tsv; every control must change the vectors or panic.
"""
import os,re,subprocess
from pathlib import Path

GUARD='''
thread_local! {
    static ACTIVE: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}
static REACHED: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
pub struct Entry;
impl Drop for Entry {
    fn drop(&mut self) {
        ACTIVE.with(|a| a.borrow_mut().pop());
    }
}
pub fn enter(name: &'static str) -> Entry {
    ACTIVE.with(|a| a.borrow_mut().push(name));
    Entry
}
// Record the entries this K call runs under; true when it is a control's.
pub fn perturbed() -> bool {
    ACTIVE.with(|a| {
        let a = a.borrow();
        if let Ok(path) = std::env::var("KH_REACH") {
            let mut seen = REACHED.lock().unwrap();
            for name in a.iter() {
                if !seen.contains(name) {
                    seen.push(name);
                    use std::io::Write;
                    let mut f = std::fs::OpenOptions::new().append(true).create(true).open(&path).unwrap();
                    writeln!(f, "{name}").unwrap();
                }
            }
        }
        std::env::var("KH_ENTRY").is_ok_and(|e| a.iter().any(|n| *n == e))
    })
}
'''

def entries(text,file):
    """The public functions of one adapter file, with the offset just
    inside each body. Trait methods of public types count too."""
    found=[]
    for m in re.finditer(r'(?m)^([ \t]*)(?:pub fn|fn fmt)\b',text):
        indent=m[1]
        name=re.match(r'\s*(?:pub )?fn (\w+)',text[m.start():])[1]
        owner=''
        if indent:
            impl=[i for i in re.finditer(r'(?m)^impl\b[^\n]*?(?:for )?\s*(\w+)(?:<[^>]*>)?\s*\{$',text[:m.start()])]
            owner=impl[-1][1]+'::' if impl else ''
        depth=0
        i=m.end()
        while True:
            c=text[i]
            if c in '(<[': depth+=1
            elif c in ')>]' and text[i-1]!='-': depth-=1
            elif c=='{' and depth==0: break
            i+=1
        found.append((f'{file}::{owner}{name}',i+1))
    return found

def guard(tmp,work,run,expected):
    binding=(work/'abi/kh.rs').read_text()
    dest=tmp/'plan/kernel-helpers/src'
    calls=set(re.findall(r'k::(kh_\w+)\(', '\n'.join(f.read_text() for f in dest.glob('*.rs'))))
    names=set(re.findall(r'^pub fn (kh_\w+)\(',binding,re.M))
    # kh_sha is a K-internal helper, reached by structure, shape and digest.
    assert names-calls=={'kh_sha'} and not calls-names,(names-calls,calls-names)
    def inject(m):
        name=m[1]
        value='u32::MAX' if name=='kh_next' else 'Default::default()'
        return m[0]+f'''
    if std::env::var("KH_SKIP").as_deref()==Ok("{name}") || crate::k::perturbed() {{
        return Ok({value});
    }}
'''
    (dest/'guard.rs').write_text(re.sub(r'^pub fn (kh_\w+)\(.*?\{',inject,binding,flags=re.M)+GUARD)
    # Mark each public entry of the adapter's own text in the overlay.
    edited={}
    listed=[]
    for f in sorted(Path('oracle/adapter').glob('*.rs')):
        target=dest/('lib.rs' if f.stem=='lib' else f.name)
        if f.stem in ('build','pack','views','edit','frames','analysis') or not target.exists(): continue
        own=f.read_text()
        whole=target.read_text()
        start=whole.index(own)
        found=entries(own,f.stem)
        listed+=[n for n,_ in found]
        for name,at in reversed(found):
            own=own[:at]+f'let _kh_entry=crate::k::enter("{name}");'+own[at:]
        edited[target]=whole
        target.write_text(whole[:start]+own+whole[start+len(f.read_text()):])
    assert len(set(listed))==len(listed),listed
    lib=dest/'lib.rs'
    reach=work/'reached.txt'
    try:
        lib.write_text(lib.read_text().replace('concat!(env!("OUT_DIR"), "/kh.rs")','"guard.rs"'))
        reach.unlink(missing_ok=True)
        baseline=run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=tmp)
        assert baseline==expected
        binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/examples/vectors'
        def refusal(env):
            try:
                p=subprocess.run([binary],cwd=tmp,env=dict(os.environ,**env),
                                capture_output=True,text=True,timeout=120)
            except subprocess.TimeoutExpired:
                return 'hang'
            if p.returncode:
                assert p.returncode==101 and 'panicked at' in p.stderr,(env,p.stderr)
                return 'panic'
            return 'vector difference' if p.stdout!=expected else None
        p=subprocess.run([binary],cwd=tmp,env=dict(os.environ,KH_REACH=str(reach)),capture_output=True,text=True,timeout=600)
        assert p.returncode==0 and p.stdout==expected
        reached=set(reach.read_text().split())
        assert reached<=set(listed),reached-set(listed)
        exempt=dict(line.split('\t',1) for line in Path('oracle/entries.tsv').read_text().splitlines())
        if set(listed)-reached!=set(exempt):
            raise ValueError(f'Entries that reach no K call: {sorted(set(listed)-reached)}; listed in oracle/entries.tsv: {sorted(exempt)}')
        refused={}
        for name in sorted(calls):
            why=refusal(dict(KH_SKIP=name))
            if why: refused[name]=why
        print('Rejected',len(refused),'of',len(calls),'early returns',flush=True)
        if calls-refused.keys():
            raise ValueError(f'Unobserved K bypasses: {sorted(calls-refused.keys())}')
        controls={}
        for name in sorted(reached):
            why=refusal(dict(KH_ENTRY=name))
            if why: controls[name]=why
        print('Rejected',len(controls),'of',len(reached),'entries answering without K;',len(exempt),'entries listed as reaching no K',flush=True)
        if reached-controls.keys():
            raise ValueError(f'Entries whose answer does not depend on K: {sorted(reached-controls.keys())}')
        return dict(exports=refused,entries=len(listed),entry_controls=controls,no_k=sorted(exempt))
    finally:
        for target,text in edited.items():
            target.write_text(text)
        (dest/'guard.rs').unlink()
