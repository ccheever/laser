"""Compile the selected view.rs methods with the two original rig producers."""
from pathlib import Path
import os

src = (Path(os.environ['RUST_TREE'])/'game/core/src/view.rs').read_text()
a=src.index('#[derive(Clone)]\nstruct AnchorRevision')
b=src.index('impl KeptView {',a)
c=src.index('    fn camera(x: f32)',src.index('mod reframing_tests'))
d=src.index('    struct Scene<',c)
e=src.index('    pub fn rig<T: Rig + Clone>')
f=src.index("    /// Cuts this run",e)
g=src.index('    pub fn cut_rig(')
h=src.index('    #[cfg(all(test',g)
i=src.index('    fn rig_tick(')
j=src.index('    fn validate_camera(',i)
Path('rig_body.rs').write_text(src[a:b]+src[c:d]+
    "impl Host {\n"+src[g:h]+src[i:j]+"}\nimpl Visit<'_> {\n"+src[e:f]+"}\n")
# The external observer cannot construct the non-exhaustive Shot by
# struct update. Use its public constructor with the same three fields.
path=Path('rig_body.rs')
original=path.read_text()
old="""Shot {
            moving: shot.moving && !collapsed,
            ..shot
        }"""
assert original.count(old)==1
path.write_text(original.replace(old, 'Shot::new(shot.camera, shot.cut, shot.moving && !collapsed)'))
