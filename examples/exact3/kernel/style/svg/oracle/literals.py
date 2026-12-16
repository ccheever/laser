"""The Rust interface requires static constants for SVG length units."""
import re
from pathlib import Path

def length(here):
    code=(here.parent/'viewport.lsrk').read_text()
    defs=dict(re.findall(r'^const KS_SVG_LENGTH_(\w+): [^=]+=b?(.+)$',code,re.M))
    names=defs['NAMES'].strip('"').split('|')
    units=(here.parent/'length.lsrk').read_text()
    values=dict(re.findall(r'word: b"(\w+)"\): return ([.\d/]+)$',units,re.M))
    values['']=values['px']
    table=','.join(f'("{name}",{values[name]})' for name in names)
    public=f'''/// Name used in attribute diagnostics.
pub const ATTRIBUTE_LENGTH_DIAGNOSTIC:&str={defs["DIAGNOSTIC"]};
impl Length {{
    /// Zero units.
    pub const ZERO: Length=Length::Units(f32::from_bits({defs["ORIGIN"]}));
    /// Unit names and scale factors.
    pub const ABSOLUTE_UNITS: &'static [(&'static str, f32)]=&[{table}];
}}'''
    return (here/'length.inc').read_text().replace('// PUBLIC_LITERALS',public)
