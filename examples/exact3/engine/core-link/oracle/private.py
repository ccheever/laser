"""Access private Rust reference functions without replacing their bodies."""
def access(copy):
    for name,src in {
        'grid':'''
pub fn configured(p:&Plan)->Option<Vec<u32>> {
    let result=configure_with(p,exact_core_layout::driver_all_without_inline(),|_,rows|Err(rows.keys().map(u32::to_string).collect::<Vec<_>>().join(",")));
    match result {
        Ok(_)=>Some(vec![]),
        Err(e) if e=="unsupported grid-template-columns value"=>None,
        Err(e)=>Some(e.split(',').map(|s|s.parse().unwrap()).collect())
    }
}
''',
        'style':'''
pub(crate) fn probe_intern(d:exact_kernel_style::Dimension)->u32{math::intern(d)}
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
pub use grid::configured;
pub use style::probe_lower;
pub fn resolve_font(id:u32)->Option<exact_core::layout_seam::FontCalculation>{
    style::math::resolve_font(id,[321.5,753.25],17.25,19.)
}
pub fn intern_dimension(d:exact_kernel_style::Dimension)->u32{style::probe_intern(d)}
pub fn terminal_parts(p:&Plan)->Result<(String,bool),String>{emit_for(p,true,false,false,None,false,false)}
pub fn box_supports(id:u16)->bool{style::probe_box(id)}
pub fn returns(code:&[u8],start:usize)->bool{style::probe_returns(code,start)}
pub fn blur(v:&[Option<f32>])->Option<f32>{style::paint_values::probe_blur(v)}
'''
    }.items():
        with (copy/(name+'.rs')).open('a') as f: print(src,file=f)
    from pathlib import Path
    with (copy/'style.rs').open('a') as f: print(Path(__file__).with_name('box_probe.rs').read_text(),file=f)
