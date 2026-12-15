"""Build a private workspace with the adapter and byte-identical Rust test bodies."""
import os, re, shutil
from pathlib import Path

here = Path(__file__).resolve().parent
pin = Path(os.environ["RUST_TREE"])
out = Path(os.environ["O"])
ws = out/'integrated'
if ws.exists():
    shutil.rmtree(ws)
shutil.copytree(pin/'game',ws/'game',symlinks=True)
for part in ['apple','android','gpu']:
    (ws/part).symlink_to(pin/part, target_is_directory=True)
shutil.copy(pin/'rust-toolchain.toml',ws)
original = pin/'game/math/src'
src = ws/'game/math/src'
lib = (original/'lib.rs').read_text()
v = (original/'vector.rs').read_text()
unit = lib[lib.index('#[cfg(test)]'):]
near = v[v.index('#[cfg(test)]'):v.index('impl Quat {')]
(src/'lib.rs').write_text((here/'lib.rs').read_text()+'\n'+unit+'\n'+near)
for n in ('mix','vector'):
    (src/f'{n}.rs').unlink()
names = re.search(r'const GM_NAMES: Slice\[u8\]=b"(.*?)"', (here.parents[1]/'data.lsrk').read_text())[1]
(out/'names.txt').write_text(names)

# Only instantiate the macros in the pinned consumer and doctest. The
# generated functions have already been compiled by Laser at this point.
shader = (original/'shader_fns.rs').read_text()
doc = shader[shader.index('/// Defines functions once'):shader.index('#[macro_export]')]
glue = (here/'shader_fns.rs').read_text()
# Match complete token trees, so an edited definition can never silently
# run code generated from a different body. Ignore documentation only.
def matcher(body):
    body = re.sub(r'///[^\n]*','',body)
    return re.sub(r'\bfn (\w+)',r'$(#[$\1:meta])* fn \1',body)

ramp = matcher((here.parents[1]/'shaders/ramp.def').read_text())
sampling = (pin/'game/core/src/sampling.rs').read_text()
sampling = matcher(sampling.split('shader_fns! {',1)[1].rsplit('}',1)[0])
glue += doc+'''#[macro_export]
macro_rules! shader_fns {
    (RAMP_INPUT)=>{
        pub use $crate::shader_fns::{ramp_height,RAMP as TEXT};
    };
    (SAMPLING_INPUT)=>{
        pub use $crate::shader_fns::{SAMPLING as TEXT,TRACK_FUNCTIONS};
    };
}
'''
glue=glue.replace('RAMP_INPUT',ramp).replace('SAMPLING_INPUT',sampling)
names=[]
for name,args,ty in re.findall(r'pub fn gm_(exact_track_\w+|ramp_height)\((.*?)\)->(\w+):', (out/'definitions.lsrk').read_text()):
    if name!='ramp_height':
        names.append(name)
    values=','.join(arg.split(':')[0] for arg in args.split(','))
    glue+=f'pub fn {name}({args})->{ty}{{k::gm_{name}({values}).unwrap()}}\n'
assert len(names)==8
(src/'shader_fns.rs').write_text(glue.replace('TRACK_FUNCTIONS',','.join(names)))
for test in (pin/'game/math/tests').glob('*.rs'):
    assert test.read_bytes()==(src.parent/'tests'/test.name).read_bytes()

# Preserve the public type names in the consuming Rust crate.
bindings=(out/'native/math.rs').read_text()
for emitted,public in [('GMV2','Vec2'),('GMV3','Vec3'),('GMQuat','Quat')]:
    bindings=re.sub(r'\b'+emitted+r'\b',public,bindings)
# Replace the binding generator's semantics with runtime K calls.
for public in ('Vec2','Vec3','Quat'):
    old = '#[derive(Copy, Clone, Debug, Default, PartialEq)]\npub struct '+public+' {'
    assert bindings.count(old)==1
    # ABI out slots must not recursively invoke the public Default trait.
    # The temporary is overwritten before any successful return.
    fields={'Vec2':'xy','Vec3':'xyz','Quat':'xyzw'}[public]
    slot=public+'{'+','.join(f+':0.0' for f in fields)+'}'
    init='<'+public+' as Default>::default()'
    assert init in bindings
    bindings=bindings.replace(init,slot)
    bindings=bindings.replace(old,'#[derive(Copy, Clone)]\npub struct '+public+' {')
(out/'bindings.rs').write_text(bindings)
shutil.copyfile(here/'audit.rs',src.parent/'tests/audit.rs')
