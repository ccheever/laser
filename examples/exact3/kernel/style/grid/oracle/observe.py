from pathlib import Path

def install(root,integrated):
    style=root/'src/style'
    p=style/'k_grid.rs'
    if not integrated:
        original=(style/'grid.rs').read_text()
        p.write_text(original.replace('mod parse;', '#[path="grid/parse.rs"] mod parse;'))
    host=root/'src/style.rs'
    h=host.read_text()
    if '#[path="style/k_grid.rs"]' not in h:
        host.write_text(h.replace('pub mod grid;', '#[path="style/k_grid.rs"] pub mod grid;'))
    none="code(s,2)" if integrated else 'u32::from(parse_css_idents(s).is_some_and(|a|a.len()==1 && a[0].eq_ignore_ascii_case("none")))'
    with p.open("a") as out:
        out.write("""
#[doc(hidden)]
pub fn ks_words(s:&str)->[u32;3] {
    [check_auto_flow(s).map_or(0,|e|e as u32+1), check_justify_items(s).map_or(0,|e|e as u32+1),
     %s]
}
#[doc(hidden)]
pub fn ks_ident(s:&str)->(bool,String){(valid_grid_ident(s),css_ident(s))}
"""%none)
    ex=root/'examples'
    (ex/"grid_construct.inc").write_text(Path(__file__).with_name("construct.inc").read_text())
    ex.mkdir(exist_ok=True)
    (ex/'grid_admit.inc').write_text(Path(__file__).with_name('admit.inc').read_text())
    (ex/'grid_lex.inc').write_text(Path(__file__).with_name('lex.inc').read_text())
    with p.open('a') as out:
        out.write("""
#[doc(hidden)]
pub fn ks_math(s:&str,canonical:bool)->Option<String>{
    let c=super::calc::grid(s,canonical)?;
    let mut text=String::new();
    c.css(&mut text);
    Some(text)
}
""")
