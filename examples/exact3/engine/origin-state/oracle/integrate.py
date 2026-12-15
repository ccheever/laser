from pathlib import Path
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
    root='#![allow(dead_code,unused_imports)]\n'+lines('lib',(7,10),(28,52),(65,183),(197,232),(564,566))
    root+='pub mod time; pub use time::MAX_CLOCK_MS;\n'+lines('paged',(56,86))
    root+='#[cfg(test)]mod fold;\n#[cfg(test)]use fold::{Run,Step};\n#[cfg(test)]mod shapes{use super::*;\n'
    root+=lines('lib',(256,277),(289,299),(370,382)).replace('struct ','pub(super) struct ').replace('enum AdmissionJournal','pub(super) enum AdmissionJournal')
    pre,post=root.split('mod shapes{')
    root=pre+'mod shapes{'+re.sub(r'(?m)^    (\w+: )',r'    pub(crate) \1',post)+'}\n#[cfg(test)]use shapes::*;\n'
    root+=re.sub(r'const (OS_\w+): u32=(\d+)','const \\1:u32=\\2;', '\n'.join(re.findall('const OS_\\w+: u32=\\d+',Path('types.lsrk').read_text())))+'\n'
    messages=re.findall(r'const OS_MSG_(\d+): Slice\[u8\]=b(".*")',Path('messages.lsrk').read_text())
    root+='fn message(n:u32)->&\'static str{match n{'+''.join(i+'=>'+s+',' for i,s in messages)+'_=>panic!("bad status {n}")}}\n'
    root+=(A/'state.rs').read_text()
    counts=re.findall(r'pub (\w+): usize,',lines('lib',(200,232)))
    assert len(counts)==18
    root+='impl OriginState{pub fn counts(&self)->OriginCounts{OriginCounts{'+''.join(('#[cfg(debug_assertions)]' if i in (8,9,10) else '')+k+':self.vm.get('+str(i+64)+') as usize,' for i,k in enumerate(counts))+'}}}\n'
    write('lib.rs',root+lines('lib',(1178,None)))
    write('fold.rs',lines('fold',(16,25),(48,52),(67,87),(128,137),(160,164),(199,205))+(A/'fold.rs').read_text())
    write('vm.rs',(A/'vm.rs').read_text())
    write('time.rs',lines('time',(1,33),(90,98),(104,129),(233,247))+(A/'time.rs').read_text()+lines('time',(332,None)))
    assert (D/'src/fold_tests.rs').read_bytes()==(src/'fold_tests.rs').read_bytes()
    assert (T/'engine/origin/development/tests/compiled.rs').read_bytes()==(R/'engine/origin/development/tests/compiled.rs').read_bytes()
if __name__=='__main__':
    create()
    subprocess.run('cargo test --lib --test compiled --locked --offline'.split(),cwd=I,check=True)
