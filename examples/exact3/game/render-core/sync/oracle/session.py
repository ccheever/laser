"""Build the persistent owner separately, as required by the native owner ABI."""
from pathlib import Path
import hashlib
import os
import re
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
root = group.parent
laser = os.environ['LASER']


def source(owner):
    files = [root/'types.lsrk']
    files.extend(root/'vendor/game/core/shared'/name for name in ['payload.lsrk','instance.lsrk'])
    files.append(group/'vendor/game/core/shared/owner.lsrk')
    files.extend(root/'shared/contracts'/name for name in ['seats.lsrk','passes.lsrk','instance_rows.lsrk'])
    for name in (group/'native/sources.order').read_text().split():
        if owner or name!='owner.lsrk':
            files.append(group/'native'/name)
    body='\n'.join(path.read_text() for path in files)
    return re.sub('^pub fn ', 'fn ',re.sub('^from .*','',body,flags=re.M),flags=re.M)


def build(work):
    body=source(True)
    (work/'rcsync.lsrk').write_text(body)
    subprocess.run([laser,'build','rcsync.lsrk','--release','--lean','--owner','RcSyncSession',
                    '--emit-abi','bindings','--static-lib','librcsync.a'],cwd=work,check=True)
    return hashlib.sha256(body.encode()).hexdigest()


def install(src):
    target=Path(os.environ['CARGO_TARGET_DIR'])
    work=Path(tempfile.mkdtemp(dir=target,prefix='session.'))
    digest=build(work)
    binding=work/'bindings/rcsync.rs'
    if os.getenv('RC_SYNC_TRACE'):
        binding=witness(binding)
    name='rc_sync_'+hashlib.sha256((digest+binding.read_text()).encode()).hexdigest()[:16]
    deps=target/'rc-ffi'
    deps.mkdir(exist_ok=True)
    subprocess.run(['rustc','--edition=2021','-O','--crate-name',name,'--crate-type=rlib',
                    str(binding),'-Lnative=.','-lstatic=rcsync','-o',deps/f'lib{name}.rlib'],
                   cwd=work,check=True)
    with (src/'renderer.rs').open('a') as handle:
        handle.write(f'\nextern crate {name} as sync_host;\n')


if __name__=='__main__':
    build(Path(sys.argv[1]))


def witness(binding,unit="owner",source=None):
    """Only instrument the group integration rlib generated in scratch."""
    def instrument(match):
        entry = 'rc_'+unit+'_' + match[2]
        return match[1]+'''
        static CHECK: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
        let check=*CHECK.get_or_init(||match std::env::var("RC_CHECK_CALL").as_deref(){
            Ok("trace")=>1, Ok("ENTRY")=>2, Ok("replace_ENTRY")=>3, _=>0
        });
        if check==2 {
            eprintln!("BYPASSED ENTRY");
            return Err(Error::Refused);
        }
        if check==1 {
            std::thread_local!(static SEEN:std::cell::Cell<bool>=const{std::cell::Cell::new(false)});
            if !SEEN.replace(true) { eprintln!("ENTERED ENTRY"); }
        }
        let result=(||{
'''.replace('ENTRY',entry)+match[3]+'''
        })();
        if check==3 && result.is_ok() {
            eprintln!("REPLACED ENTRY");
            return Ok(SUBSTITUTE);
        }
        result
'''.replace('ENTRY',entry).replace('SUBSTITUTE', '4294967296u64' if entry=='rc_motion_probe' else 'Default::default()')
    result,n=re.subn(r'^(    pub fn r#(\w+)\([^\n]+\{\n)((?:        [^\n]*\n)+)',instrument,binding.read_text(),flags=re.M)
    assert n and n==len(re.findall(r'^\tfn ',source or (group/'native/owner.lsrk').read_text(),re.M))
    path=binding.parent/'traced.rs'
    path.write_text(result)
    return path
