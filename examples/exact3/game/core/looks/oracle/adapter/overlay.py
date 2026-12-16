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
s=s.replace('self.projection.as_ref()?.state.any().downcast_ref()', 'self.projection.as_deref()')
s=s.replace('rows.values.iter()', 'rows.range(false,0).iter().map(|change|change.value().unwrap())')
i=s.index('            let from = rows.log.partition_point')
j=s.index('        })',i)
s=s[:i]+'            rows.range(true,since).iter()\n'+s[j:]
s=s.replace('rows.names.get(name).map(|at| &rows.values[at])', 'rows.find(name)')
i=s.index('.get_or_insert_with(|| crate::looks::Projected')
j=s.index('\n}',i)
s=s[:i]+'.get_or_insert_with(|| Box::new(Rows::new(Published::ID)));'+s[j:]
assert s.count('let bytes = data::encode(value);')==1
s=s.replace('(self.name, T::shape())','Catalog::sidecar::<T>(self.name)')
s=s.replace('    shape: fn() -> data::Shape,','''    shape: fn() -> data::Shape,
    input: Rc<Input>,
    decoder: u32,
    declaration: u32,''')
s=s.replace('let bytes = data::encode(value);','''let bytes = encode_registered(value);
        let shape=T::shape();''')
s=s.replace('refusal: publication_limit(&T::shape(), &bytes),','''refusal: publication_limit(&shape, &bytes),
            input: Rc::new(Input::new(&shape)),
            decoder: decoder::<T>(),
            declaration: u32::MAX,''')
s=s.replace('(self.shape)() == (other.shape)()', 'same_shape(&(self.shape)(),&(other.shape)())')
a=s.index('        let Some(value) = self.publication(key.name)')
b=s.index('\n    }',a)
s=s[:a]+'''        let Some(rows)=self.publication_rows() else { return Ok(None); };
        let Some(value)=rows.find(key.name) else {
            assert_eq!(rows.registration.select(u32::MAX,u32::MAX),0);
            return Ok(None);
        };
        let (name,requested)=key.shape();
        let published=(value.shape)();
        let mut table=rows.registration.candidate(&rows.strings);
        let request=table.bind(name,&Input::new(&requested),decoder::<T>());
        table.freeze();
        let answer=table.select(value.declaration,request);
        match answer as u32 {
            0=>return Ok(None),
            1=>assert_eq!(answer>>32,decoder::<T>() as u64),
            2=>return Err(Rows::diagnostic(name,&published,format!("{requested:?}"),false)),
            _=>unreachable!(),
        }
        decode_registered(value.bytes(),(answer>>32) as u32).map(Some).map_err(|why|
            Rows::diagnostic(name,&published,why.to_string(),true))'''+s[b:]
a=s.index('#[derive(Clone)]\nenum Pending')
s=s[:a]+(here/'names.rs').read_text()+'\n'+(here/'batch.rs').read_text()+'\n'+(here/'project.rs').read_text()+'\n'+s[s.index('#[cfg(all(test, debug_assertions))]',a):]
p.write_text(s+'\n'+(here/'codec.rs').read_text()+'\n'+(here/'catalog.rs').read_text())
from looks import route
p=src/'looks.rs'
p.write_text(route(p.read_text()))
with (src/'lib.rs').open('a') as f:
    f.write("""
#[doc(hidden)]
pub use looks::{__LookTrack,__look_until};
#[allow(unsafe_code, unused_imports, dead_code)]
mod projection {
    #[link(name = "projection", kind = "static")]
    extern "C" {}
    include!(env!("LINK_ABI"));
}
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
env=dict(os.environ,LOOKS_ABI=skip.instrument(work,src),LINK_ABI=skip.owner(work),LOOKS_SKIP="",CARGO_ENCODED_RUSTFLAGS=f'-Lnative={work}',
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
result['exact-game-core']['bypass_refusals'].update(skip.check_owner(root/'game',env,work))
(work/'adapter.json').write_text(json.dumps(result))
