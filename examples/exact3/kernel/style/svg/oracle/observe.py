def install(root,integrated):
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
