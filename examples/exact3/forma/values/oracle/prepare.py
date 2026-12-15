import re
def prepare(c,stock):
    text=(stock/'forma/src/css.rs').read_text().split('#[cfg(test)]')[1]
    cases=re.findall(r'parse\(("(?:[^"\\]|\\.)*")\)',text)
    assert len(cases)==4
    c.write(stock/'forma/examples/inputs/css_cases.rs','BTreeSet::from(['+','.join(x+'.to_string()' for x in cases)+'])')

def bypass(c, src, group):
    path = src/'css.rs'
    original=path.read_text()
    head=original[:original.index("/// `what`")]
    k=(group/'css.lsrk').read_text()
    for key in ('BYTES','DEPTH'):
        limit=re.search(r'FORMA_VALUE_'+key+r': u32=(\d+)',k)[1]
        assert f'MAX_VALUE_{key}: usize = {limit};' in head
    c.write(path,head+(group/'oracle/adapter/css.rs').read_text()+original[original.index('#[cfg(test)]'):])
    c.write(src/'motion.rs',(group/'oracle/adapter/motion.rs').read_text())
    def adapt(file, adapter, first, stop):
        path=src/file
        orig=path.read_text()
        impl=(group/'oracle/adapter'/adapter).read_text()
        c.write(path,orig[:orig.index(first)]+impl+'\n'+orig[orig.index(stop):])
    adapt('typeface.rs','family.rs','pub fn family_names','/// The kind a value')
    adapt('shadow.rs','shadow.rs','pub(crate) fn split','/// Whether a value reads')
    path=src/'measure.rs'
    orig=path.read_text()
    c.write(path,orig[:orig.index("impl Kind {")]+(group/'oracle/adapter/measure.rs').read_text()
            +orig[orig.index("/// A folded length"):orig.index("/// A number as CSS")]
            +orig[orig.index("/// The kind a value"):])
    path=src/'residual.rs'
    orig=path.read_text()
    assert "const FORMA_ATOMS: u32=256" in (group/'residual.lsrk').read_text()
    assert "MAX_RESIDUAL_ATOMS: usize = 256" in orig
    c.write(path,orig[:orig.index("impl Residual {")]+(group/'oracle/packet.rs').read_text()
            +(group/'oracle/adapter/residual.rs').read_text()+orig[orig.index("#[cfg(test)]"):])
    return ['css.rs','motion.rs','residual.rs','typeface.rs::family_names','shadow.rs::split','measure.rs::{num,Kind}']
