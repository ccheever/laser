from pathlib import Path
here=Path(__file__).parent
def cut(s,start,end,insert=''):
    a=s.index(start)
    return s[:a]+insert+s[s.index(end,a):]

def apply(dest):
    home=dest/'kernel/style/src/style'
    s=(home/'grid.rs').read_text().replace('mod parse;', '#[path="grid/k_parse.rs"] mod parse;')
    s=cut(s,'    #[cfg(target_arch = "wasm32")]\n    finite: bool,','/// One edge of a grid placement.',"    info:u64,\n}\n"+(here/'snapshot.inc').read_text()+"\n")
    s=cut(s,'impl GridLine {',"/// An item's placement",'''impl GridLine {
    #[doc(hidden)]
    pub fn is_valid(&self)->bool{
        let (kind,value,name)=packed(self);
        k::ks_grid_valid_line(kind,value,name.as_bytes()).unwrap()
    }
}

''')
    s=cut(s,'/// The grid grammars','/// A minimum breadth', 'pub fn link(){let _=links();}\n')
    s=cut(s,'impl GridPlacement {','#[cfg(not(target_arch = "wasm32"))]\n#[cfg(test)]',(here/'rows.inc').read_text()+'\n')
    s=s.replace('use cssparser::{serialize_identifier, Parser, ParserInput, Token};','')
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
