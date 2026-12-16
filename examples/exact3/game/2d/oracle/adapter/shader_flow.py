"""Exercise the actual shader wrappers and a same-length post-call substitution."""
from pathlib import Path
import re

def check(run,work,src,rlib):
    layer=(src/'layers.rs').read_text()
    particle=(src/'particles.rs').read_text()
    layer=re.search(r'^fn layer_patch\(.*?^}',layer,re.M|re.S)[0]
    particle=re.search(r'^    fn patch_shader\(&self, wgsl: String, faults: u32\).*?^    }',particle,re.M|re.S)[0]
    code=Path(__file__).with_suffix('.rs').read_text()
    (work/'shader_flow.rs').write_text(code.replace('// LAYER',layer).replace('// PARTICLE',particle))
    run('rustc','--edition=2021','-O','--extern','native='+str(rlib),'shader_flow.rs','-o','shader_flow')
    layers,particles=map(int,run('./shader_flow').split())
    assert (layers,particles)==(4,2)
    return dict(layer_substitutions=layers,particle_substitutions=particles)
