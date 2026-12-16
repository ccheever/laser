from pathlib import Path
import witness
import os,shutil,re,subprocess
from join import S
R=Path(os.environ['R'])
A=Path('oracle/adapter')
T=S/'tree'
D=T/'engine/origin-state'
I=S/'int'
def create():
    # Rebuild only our disposable integration copy. Reusing the directory
    # would collide with symlinks and could leave stale adapter modules.
    assert T==Path(os.environ['CARGO_TARGET_DIR'])/'origin-state-work'/'tree'
    if T.exists():
        shutil.rmtree(T)
    shutil.copytree(R,T,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    I.mkdir(exist_ok=True)
    for name in ['Cargo.toml','Cargo.lock','build.rs','notebook.rs']:shutil.copy(A/name,I)
    shutil.copy(A/'build.rs',D)
    # No algorithms are imported. Extract public wire declarations and
    # private test fixture types from the pin to avoid declaration drift.
    src=R/'engine/origin-state/src'
    def lines(name,*pairs):
        text=(src/(name+'.rs')).read_text().splitlines(True)
        return ''.join(''.join(text[a-1:b]) for a,b in pairs)
    def write(name,s):
        (D/'src'/name).write_text(s)
    entries=set()
    witness.bindings()
    write('audit.rs',(A/'audit.rs').read_text())
    def wrap(name):
        return witness.instrument((A/(name+'.rs')).read_text(),entries)
    root='#![allow(dead_code,unused_imports)]\n'+lines('lib',(7,10),(28,52),(65,183),(197,232),(564,566))
    root+='pub mod time; pub use time::MAX_CLOCK_MS;\n'+lines('paged',(56,86))
    root+='#[cfg(test)]mod fold;\n#[cfg(test)]use fold::{Run,Step};\n#[cfg(test)]mod shapes{use super::*;\n'
    root+=lines('lib',(256,277),(289,299),(370,382)).replace('struct ','pub(super) struct ').replace('enum AdmissionJournal','pub(super) enum AdmissionJournal')
    pre,post=root.split('mod shapes{')
    root=pre+'mod shapes{'+re.sub(r'(?m)^    (\w+: )',r'    pub(crate) \1',post)+'}\n#[cfg(test)]use shapes::*;\n'
    root+=re.sub(r'const (OS_\w+): u32=(\d+)','const \\1:u32=\\2;', '\n'.join(re.findall('const OS_\\w+: u32=\\d+',Path('types.lsrk').read_text())))+'\n'
    messages=re.findall(r'const OS_MSG_(\d+): Slice\[u8\]=b(".*")',Path('messages.lsrk').read_text())
    root+='fn message(n:u32)->&\'static str{match n{'+''.join(i+'=>'+s+',' for i,s in messages)+'_=>panic!("bad status {n}")}}\n'
    root+='pub mod audit;\n'+wrap('state')
    counts=re.findall(r'pub (\w+): usize,',lines('lib',(200,232)))
    assert len(counts)==18
    root+=witness.instrument('impl OriginState{\n    pub fn counts(&self)->OriginCounts{OriginCounts{'+''.join(('#[cfg(debug_assertions)]' if i in (8,9,10) else '')+k+':self.vm.get('+str(i+64)+') as usize,' for i,k in enumerate(counts))+'}\n    }\n}\n',entries)
    write('lib.rs',root+lines('lib',(1178,None)))
    write('fold.rs',lines('fold',(16,25),(48,52),(67,87),(128,137),(160,164),(199,205))+wrap('fold'))
    vm=(A/'vm.rs').read_text().replace('/state/state.rs','/audit/state.rs')
    vm=vm.replace('if self.call(57, &[]) == 0 {',
        'if self.call(57, &[]) == 0 && std::env::var_os("OS_FORCE_COLLECTION").is_none() {')
    vm=vm.replace('    }\n    pub fn call(', """
        if let Some(path)=std::env::var_os("OS_GROWTH") {
            use std::io::Write;
            let mut f=std::fs::OpenOptions::new().append(true).open(path).unwrap();
            writeln!(f,"{} {} {}",live,self.mirrors.borrow().len(),self.records.borrow().len()).unwrap();
        }
    }
    pub fn call(""")
    write('vm.rs',vm)
    write('time.rs',lines('time',(1,33),(90,98),(104,129),(233,247))+wrap('time')+lines('time',(332,None)))
    (S/'entries').write_text('\n'.join(sorted(entries))+'\n')
    assert (D/'src/fold_tests.rs').read_bytes()==(src/'fold_tests.rs').read_bytes()
    assert (T/'engine/origin/development/tests/compiled.rs').read_bytes()==(R/'engine/origin/development/tests/compiled.rs').read_bytes()
if __name__=='__main__':
    create()
    subprocess.run('cargo test --lib --test compiled --locked --offline'.split(),cwd=I,check=True)

def bypass():
    # Build these negative controls separately. No stock function body is
    # available to the adapter that supplies the differential answers.
    dest=S/'bypass'
    dest.mkdir(exist_ok=True)
    shutil.copytree(D/'src',dest/'src',dirs_exist_ok=True)
    for f in ('Cargo.lock','bypass.rs'): shutil.copy(Path('oracle')/f,dest)
    shutil.copy(A/'build.rs',dest)
    manifest=Path('oracle/Cargo.toml').read_text().split('[[bin]]')[0]
    (dest/'Cargo.toml').write_text(manifest+'[lib]\nname="origin_private"\npath="src/lib.rs"\n'
                                   '[[bin]]\nname="bypass"\npath="bypass.rs"\n')
    orig=(R/'engine/origin-state/src/time.rs').read_text()
    path=dest/'src/time.rs'
    mutant=path.read_text()
    for ty,method in [('Place','validate'),('WallTime','field')]:
        source=orig.split('impl '+ty+' {',1)[1].split('pub fn '+method+'(',1)[1]
        answer=source.split('{',1)[1].split('\n    }',1)[0]
        marker='crate::audit::entry("'+ty+'::'+method+'", || {'
        start=mutant.index(marker)+len(marker)
        end=mutant.index('\n    })',start)
        # The same mutant also exercises discarded calls during the
        # result probes. Place uses the reviewer's unrelated field call.
        # WallTime discards the correct binding on its actual input.
        call='b"", true' if ty=='Place' else 'name.as_bytes(), false'
        discard='if crate::audit::perturb() { let _ = k::os_field('+call+'); }'
        mutant=mutant[:start]+discard+answer+mutant[end:]
    path.write_text(mutant)
    return dest
