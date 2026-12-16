"""Compare stock private functions with the release archive in one process."""
from harvest import artifacts,pieces

def generate(tree,work,oracle,run):
    deps,_,_=artifacts(tree,run,'differential_build')
    src=tree/'contract/lower/src'
    shim=oracle/'adapter'
    body=(work/'harvest.rs').read_text().replace('fn main() {','fn fixed() {')
    # Keep type identity between the two sides. Only the stock modules
    # see Rust implementations. The other side uses the real adapter code.
    body=body.replace('mod bundled;', '''mod bundled {
        include!("bundled.rs");
        pub fn expected(s:&str)->(bool,Option<&str>,Option<String>){
            (is_outside(s),svg_path(s),refusal("image source",s,Span::default()).map(|e|e.message))
        }
    }''')
    body+='''\nextern crate self as asset_ffi;
    mod bridge { include!("abi/assets.rs"); }
    pub use bridge::*;
    mod axis_inputs { include!("inputs.rs"); fn probe(_: &[u8]){} pub fn sample()->Vec<u8>{
        font(&[(b"wght",100.,400.,900.),(b"wdth",25.,80.,151.)]) } }
    '''
    body+=pieces(src,'fonts',('fn family_clear(', '/// Visit the literal family'))
    def module(name,prelude,code):
        return '\nmod '+name+' {\n'+prelude+'\n'+code+'\n}\n'
    body+=module('asset_document','',(oracle/'document.rs').read_text())
    body+=module('k_images','',(shim/'images.rs').read_text())
    body+=module('k_svg','use crate::icon_svg::Svg;',(shim/'icon_svg.rs').read_text())
    body+=module('k_axes','use crate::font_axes::Axes;',(shim/'font_axes.rs').read_text())
    body+=module('k_wav','use crate::sounds::Wav;',pieces(shim,'sounds',('pub(crate) fn parse(',None)))
    body+=module('k_families','use super::*;use asset_ffi as k;', 'pub '+pieces(shim,'fonts',('fn members(', 'fn template(')))
    body+=module('k_color','',(shim/'color_profile.rs').read_text().replace('fn declare_color_profiles','fn adapted_profiles'))
    body+=module('k_targets','use asset_ffi as k;',pieces(shim,'icons',('fn admitted_keys(', 'pub(crate) fn targets(')).replace('fn admitted_keys','pub fn admitted_keys'))
    (work/'generated.rs').write_text(body+(oracle/'generated.rs').read_text())
    run('rustc','-O','--edition=2024','generated.rs',*deps,'-Lnative=.','-lstatic=assets',log='differential_compile')
    log=run('./generated',log='differential')
    print(log,flush=True)
    counts={key:int(n) for key,n in (line.split() for line in log.splitlines())}
    assert counts and min(counts.values())>=1_000_000
    return counts
