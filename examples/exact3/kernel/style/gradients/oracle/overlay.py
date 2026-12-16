from pathlib import Path
here = Path(__file__).parent

def apply(dest):
    root = dest/"kernel/style/src"
    p = root/'gradient.rs'
    s = p.read_text()
    # Retain only public type/constant definitions, the tests and the
    # module boundary. The adapter supplies the methods for these types.
    def cut(a, b):
        nonlocal s
        i = s.index(a)
        s = s[:i]+s[s.index(b,i):]
    cut('impl Direction {', '/// CSS `<radial-extent>`')
    cut('impl Length {', '/// Where a gradient')
    cut('/// The grammar, once linked', 'pub const REFUSED:')
    cut('const EXTENTS:', '#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum ColorText')
    cut('/// A colour row\'s canonical CSS', '#[cfg(test)]\nmod tests;')
    s = s.replace('use std::fmt::Write as _;', '')
    files = ('reference.inc','parse.rs','methods.rs','adapter/render.rs','adapter/image.rs')
    s += '\n'+'\n'.join((here/name).read_text() for name in files)
    # Observe the final response before the next step reuses text.
    marker = 'let action = k::ks_gradient_step('
    assert s.count(marker)==1
    s = s.replace(marker, "if v[16]!=0 && (color.is_some() || v[16]==3) {crate::style::ks_observe(std::str::from_utf8(&text[..req[0]as usize]).unwrap(),color);}"+marker)
    p.write_text(s)
    (root/'gradient/placed.rs').write_text((here/'placed.rs').read_text())
