from pathlib import Path

def install(root,integrated):
    # The parent runner reserves stdout for vectors.txt. Its example
    # still checks the extra integration records in-process. The SVG
    # runner installs the original printer to record their digest too.
    here=Path(__file__).parent
    example=root/'examples'
    (example/'svg_published.txt').write_bytes((here/'published.txt').read_bytes())
    source=(here/'published.inc').read_text()
    prelude="""fn published() {
    use std::fmt::Write as _;
    let mut records=String::new();
    macro_rules! println { ($($arg:tt)*) => {writeln!(&mut records,$($arg)*).unwrap()} }
"""
    check='    assert_eq!(records,include_str!("svg_published.txt"));\n}\n'
    (example/'published.inc').write_text(prelude+source.split('{',1)[1].rsplit('}',1)[0]+check)

    with (root/'src/svg/shape.rs').open('a') as f:
        f.write("""
#[doc(hidden)]
pub fn ks_rectangle(x:f32,y:f32,w:f32,h:f32,rx:Option<f32>,ry:Option<f32>)->Option<Path>{rect(x,y,w,h,rx,ry)}
""")
    with (root/'src/svg/filter.rs').open('a') as f:
        f.write("""
#[doc(hidden)]
pub fn ks_filter(s:&str)->Option<FilterList>{FilterList::grammar(s)}
""")
    # Read the thread-local owners without invoking their lookup policies.
    for name,body in {
        'theme': '''
#[doc(hidden)]
pub fn svg_table() -> (Option<Table>, bool) {
    (ENTRIES.with(|e|e.borrow().clone()), INSIDE.with(|i|i.get()))
}
#[doc(hidden)]
pub fn svg_note(name:&str) {note(name)}
''',
        'roles': '''
#[doc(hidden)]
pub fn svg_live() -> bool {LIVE_PROPERTIES.with(|l|l.get())}
#[doc(hidden)]
pub fn svg_reports() -> Vec<((u8,u16,bool),Color)> {
    REPORTED.read().map(|r| r.iter().map(|(&key,&c)|(key,c)).collect()).unwrap_or_default()
}
''',
        'profiled': '''
#[doc(hidden)]
pub fn svg_names() -> Vec<u8> {
    DECLARED.with(|rows|rows.borrow().iter().flat_map(|(name,_,_)|
        (name.len() as u32).to_le_bytes().into_iter().chain(name.bytes())).collect())
}
'''
    }.items():
        with (root/'src/style'/(name+'.rs')).open('a') as f: f.write(body)
