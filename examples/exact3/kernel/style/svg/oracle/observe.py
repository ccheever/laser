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
