from pathlib import Path
import skip
import os, shutil, sys, re, subprocess, json

here=Path(__file__).resolve().parent
reference=Path(os.environ['RUST_TREE']).resolve()
work=Path(sys.argv[1]).resolve()
root=work/'overlay'
shutil.copytree(reference,root,symlinks=True)
src=root/'game/core/src'
from operations import install
install(root)
from codec import install_data
install_data(root)
reg=src/'registry.rs'
s=reg.read_text()
i=s.index('        None',s.index('    fn until(&self)'))
reg.write_text(s[:i]+'        crate::__look_until(true,0,&[])'+s[i+len('        None'):])
path=src/'restarts.rs'
s=path.read_text()
path.write_text(s[:s.index('trait Observed')]+(here/'restarts.rs').read_text()+s[s.index('#[cfg(all(test, debug_assertions))]\nmod tests'):])
p=src/'publish.rs'
s=p.read_text().replace('#[cfg(debug_assertions)]\nmod name_work;', '')
s=s[:s.index('fn publication_limit(')]+(here/'limit.rs').read_text()+s[s.index('#[derive(Clone, Debug, PartialEq, Eq)]\npub(crate) struct Published'):]
s=s.replace('rows.log.partition_point(|(serial, _)| *serial <= since)',
            'crate::looks::log_boundary(rows.log.len(), since, false, |i| rows.log[i].0)')
s=s.replace('self.log.partition_point(|(at, _)| *at + 1 < serial)',
            'crate::looks::log_boundary(self.log.len(), serial, true, |i| self.log[i].0)')
assert s.count('crate::looks::log_boundary(')==2
assert s.count('let bytes = data::encode(value);')==1
s=s.replace('let bytes = data::encode(value);','let bytes = encode_registered(value);')
s+='\n'+(here/'codec.rs').read_text()
s=s.replace('published != requested','!same_shape(&published,&requested)')
s=s.replace('(self.shape)() == (other.shape)()', 'same_shape(&(self.shape)(),&(other.shape)())')
assert s.count('same_shape(')==3
a=s.index('            return Err(format!(',s.index('pub fn read_publication'))
b=s.index('\n    }',a)
s=s[:a]+'''            return Err(Rows::diagnostic(name,&published,format!("{requested:?}"),false));
        }
        decode_registered(value.bytes()).map(Some).map_err(|why|
            Rows::diagnostic(name,&published,why.to_string(),true))'''+s[b:]
a=s.index('#[derive(Clone)]\nenum Pending')
s=s[:a]+s[s.index('/// Publication names to their places',a):]
s=s.replace('pending: Vec<Pending>,','''batch: gc::GcLooksBatch,
    pending: Vec<gc::GcLooksPending>,
    withdrawals: Vec<&'static str>,''')
a=s.index('    fn record(&mut self, slot:')
s=s[:a]+(here/'batch.rs').read_text()+s[s.index('\n}',a):]
s=s.replace('fn prepare(&mut self) {','''fn prepare(&mut self) {
        self.batch = gc::GcLooksBatch::default();
        self.withdrawals.clear();''')
a=s.index('    pub fn record(&mut self, serial:')
s=s[:a]+(here/'project.rs').read_text()+s[s.index('\n}',a):]
p.write_text(s[:s.index('/// Publication names to their places')]+(here/'names.rs').read_text()+'\n'+s[s.index("/// The publication list's projection"):])
from looks import route
p=src/'looks.rs'
p.write_text(route(p.read_text()))
with (src/'lib.rs').open('a') as f:
    f.write("""
#[doc(hidden)]
pub use looks::{__LookTrack,__look_until};
#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    #[link(name = "looks", kind = "static")]
    extern "C" {}
    include!(env!("LOOKS_ABI"));
}
""")
for path in (root/'game').rglob('*.rs'):
    if 'tests' in path.parts or path.name.endswith('_tests.rs'):
        assert path.read_bytes()==(reference/path.relative_to(root)).read_bytes()
env=dict(os.environ,LOOKS_ABI=skip.instrument(work,src),LOOKS_SKIP="",CARGO_ENCODED_RUSTFLAGS=f'-Lnative={work}',
         CARGO_TARGET_DIR=str(work/'integrated'),CARGO_PROFILE_DEV_DEBUG='0',CARGO_PROFILE_DEV_OPT_LEVEL='1')
# Follow game/web/bun-pin.mjs when the system Bun predates the game.
# An explicit BUN has already been put on PATH by the shell driver.
if not os.getenv('BUN') and os.getenv('HOME'):
    manager=json.loads((reference/'package.json').read_text())['packageManager']
    version=re.fullmatch(r'bun@(\d+\.\d+\.\d+)',manager)[1]
    pinned=Path(os.environ['HOME'])/('.bun-'+version)/'bin'
    if os.access(pinned/'bun',os.X_OK):
        env['PATH']=str(pinned)+os.pathsep+env['PATH']
bun_version=subprocess.check_output(['bun','--version'],cwd=root/'game',env=env,text=True).strip()
print('Bun',bun_version,flush=True)
result={}
for package in ['exact-game-core','exact-game-session']:
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
    log=work/(package+'.log')
    with log.open('w') as stream:
        p=subprocess.run(cmd,cwd=root/'game',env=env,stdout=stream,stderr=subprocess.STDOUT)
    if p.returncode:
        print(log.read_text()[-2400:])
        p.check_returncode()
    counts=re.findall(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored',log.read_text())
    assert counts and all(int(v[1])==0 for v in counts)
    result[package]=dict(command=' '.join(cmd),bun_version=bun_version,passed=sum(int(v[0]) for v in counts),ignored=sum(int(v[2]) for v in counts))
    print(result[package],flush=True)
    result[package]['bypass_refusals']=skip.check(package,root/'game',env,work)
(work/'adapter.json').write_text(json.dumps(result))
