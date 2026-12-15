"""Access private Rust reference functions without replacing their bodies."""
def access(copy):
    for name,src in {
        'style':'''
pub(crate) fn probe_box(id:u16)->bool {box_values::supports(exact_core::style_ir::StylePropId(id))}
pub(crate) fn probe_returns(code:&[u8],start:usize)->bool{returns(code,start)}
''',
        'paint_values':'''
pub(crate) fn probe_blur(v:&[Option<f32>])->Option<f32> {
    let filters=FilterList(v.iter().map(|n| match n {Some(v)=>FilterFn::Blur(*v),None=>FilterFn::Contrast(1.)}).collect());
    foreground_blur_radius(&filters)
}
''',
        'lib':'''
pub fn box_supports(id:u16)->bool{style::probe_box(id)}
pub fn returns(code:&[u8],start:usize)->bool{style::probe_returns(code,start)}
pub fn blur(v:&[Option<f32>])->Option<f32>{style::paint_values::probe_blur(v)}
'''
    }.items():
        with (copy/(name+'.rs')).open('a') as f: print(src,file=f)
