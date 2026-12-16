from pathlib import Path
here=Path(__file__).parent
def cut(s,start,end,insert=''):
    a=s.index(start)
    return s[:a]+insert+s[s.index(end,a):]

def apply(dest):
    home=dest/'kernel/style/src/style'
    s=(home/'grid.rs').read_text().replace('mod parse;', '#[path="grid/k_parse.rs"] mod parse;')
    s=cut(s,'        if parse_css_idents(text)','            return Some(Self::default());','        if code(text,2)==1 {\n')
    s=cut(s,'fn scalar(value:', 'fn track_css(')
    s=cut(s,'impl GridLine {',"/// An item's placement",'''impl GridLine {
    #[doc(hidden)]
    pub fn is_valid(&self)->bool{
        let (kind,value,name)=packed(self);
        k::ks_grid_valid_line(kind,value,name.as_bytes()).unwrap()
    }
}

''')
    s=cut(s,'        let end = match end {','        let valid = start.is_valid()')
    s=cut(s,'fn placement_css(', 'pub(super) fn set_dynamic(')
    s=cut(s,'fn check_auto_flow(text:', '#[cfg(not(target_arch = "wasm32"))]\n#[cfg(test)]')
    s=s.replace('serialize_identifier(name, &mut out).expect("writing CSS to a String cannot fail");','out.push_str(&css_ident(name));')
    (home/'k_grid.rs').write_text(s+'\n'+(here/'edges.rs').read_text())
    (home/'grid/k_parse.rs').write_text((here/'admit.inc').read_text()+'\n'+(here/'decode.inc').read_text())
    with (home/'calc/mod.rs').open('a') as f:
        f.write("""
pub(crate) fn grid_projection(words:&[u64])->Comparison {
    Comparison::intern(bridge::unpack(&mut words.chunks_exact(2)))
}
""")
    p=home.parent/'style.rs'
    p.write_text(p.read_text().replace('pub mod grid;', '#[path="style/k_grid.rs"] pub mod grid;'))
