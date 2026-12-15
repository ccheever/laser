"""Build a private workspace with the adapter and byte-identical Rust test bodies."""
import os, re, shutil
from pathlib import Path

here = Path(__file__).resolve().parent
root = Path(os.environ["LANE_ROOT"])
pin = root/'rust'
out = root/'scratch'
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
glue += doc+'''#[macro_export]
macro_rules! shader_fns {
    ($(#[$meta:meta])* fn ramp_height $($tokens:tt)*)=>{
        pub use $crate::shader_fns::{ramp_height,RAMP as TEXT};
    };
    (use exact_game_math::mix; $($tokens:tt)*)=>{
        pub use $crate::shader_fns::{SAMPLING as TEXT,TRACK_FUNCTIONS};
    };
}
'''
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

# Preserve derived Debug's public type names in the consuming Rust crate.
bindings=(out/'native/math.rs').read_text()
for emitted,public in [('GMV2','Vec2'),('GMV3','Vec3'),('GMQuat','Quat')]:
    bindings=re.sub(r'\b'+emitted+r'\b',public,bindings)
(out/'bindings.rs').write_text(bindings)
