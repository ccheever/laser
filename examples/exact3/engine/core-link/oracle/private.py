"""Access private Rust reference functions without replacing their bodies."""
def access(copy,mixed=False):
    if mixed:
        with (copy/'lib.rs').open('a') as f:
            print('pub use bridge::eval_font_ops; pub fn loan_size(n:usize)->usize{bridge::larger(n)}',file=f)
    if not mixed:
        # Expose the stock early-return boundary separately. It decides
        # whether this input ever reaches the partial K border reduction.
        predicates=copy/'predicates.rs'
        source=predicates.read_text()
        prefix=source[source.index("pub fn plan_uses_colour_roles("):source.index("    // Evaluate each border side")]
        with predicates.open('a') as f:
            print(prefix.replace("fn plan_uses_colour_roles(","fn early_roles(")+"    false\n}",file=f)
        with (copy/'lib.rs').open('a') as f:
            print('pub use predicates::early_roles;',file=f)
        with (copy/'lib.rs').open('a') as f:
            print('\npub use grid::canonical; pub fn units(n:f32,s:f64)->Option<i32>{style::oracle_units(n,s)}',file=f)
    for name,accessor in {
        'grid': '' if mixed else 'pub fn canonical(s:&str)->Option<Vec<Track>>{let mut v=vec![];lower(s,&mut v,&mut false)?;Some(v)}',
        'box_values': '' if mixed else 'pub(crate) fn oracle_units(n:f32,s:f64)->Option<i32>{units(n,s)}',
        'style':('' if mixed else 'pub(crate) use box_values::oracle_units; ')+'pub(crate) fn oracle_placement(s:&str)->Option<[u32;2]>{pack_grid_placement(s)}',
        'lib':'pub fn clip(p:&Plan)->&str{native::clipboard_admission_link(p)} pub fn bodies(p:&Plan,s:bool,d:bool)->Result<String,String>{native::body_links(p,s,d)}  pub fn placement(s:&str)->Option<[u32;2]>{style::oracle_placement(s)} pub use grid::tracks; pub fn format_op(op:exact_core_layout::math::MathOp)->String{style::math::format_op(op)} pub fn reads_env(ops:&[exact_core_layout::math::MathOp])->bool{style::math::reads_env(ops)} pub fn combine(kind:u32,size:usize,fixed:u16)->(Option<u16>,Vec<exact_core_layout::math::MathOp>){use style::math::Combine::*;let mut ops=vec![exact_core_layout::math::MathOp::Auto;size];let root=[Sum,Min,Max][kind as usize].apply(&mut ops,fixed);(root,ops.split_off(size))}'
    }.items():
        with (copy/(name+'.rs')).open('a') as f: print('\n'+accessor,file=f)
    for name,src in {
        'grid':'''pub fn configured(p:&Plan)->Option<Vec<u32>> {
    prepare_templates(p,false).ok().map(|(_,rows)|rows.into_keys().collect())
}
pub fn installed(p:&Plan)->Result<(),String>{
    let (_,rows)=prepare_templates(p,false)?;
    if rows.is_empty(){Ok(())}else{Err(format!("{rows:?}"))}
}
''' if mixed else '''
pub fn configured(p:&Plan)->Option<Vec<u32>> {
    let result=configure_with(p,exact_core_layout::driver_all_without_inline(),|_,rows|Err(rows.keys().map(u32::to_string).collect::<Vec<_>>().join(",")));
    match result {
        Ok(_)=>Some(vec![]),
        Err(e) if e=="unsupported grid-template-columns value"=>None,
        Err(e)=>Some(e.split(',').map(|s|s.parse().unwrap()).collect())
    }
}
pub fn installed(p:&Plan)->Result<(),String>{
    configure_with(p,exact_core_layout::driver_all_without_inline(),|_,rows|Err(format!("{rows:?}"))).map(|_|())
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
pub use grid::{configured,installed};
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
    fetch_probe(copy,mixed)
    border_probe(copy,mixed)
    with (copy/'lib.rs').open('a') as f: print('pub use style::padding_test;',file=f)
    with (copy/'lib.rs').open('a') as f: print('pub use style::paint_values::ease_test;',file=f)
    from pathlib import Path
    with (copy/'paint_values.rs').open('a') as f: print(Path(__file__).with_name('easing_probe.rs').read_text(),file=f)
    with (copy/'style.rs').open('a') as f: print(Path(__file__).with_name('padding_probe.rs').read_text(),file=f)
    with (copy/'style.rs').open('a') as f: print(Path(__file__).with_name('box_probe.rs').read_text(),file=f)

def fetch_probe(copy,mixed):
    p=copy/'lib.rs'
    sig='pub fn fetch_test(empty:bool, failures:bool, pages:bool, ids:&[u32])->String'
    if mixed:
        code='bridge::product::fetch_link(empty,failures,pages,ids)'
    else:
        # The surrounding plan supplies four facts. Extract both the actual
        # BTreeSet construction and the original rendering statements.
        src=p.read_text()
        code='let delivered: Vec<_> = ids.iter().map(|&id|(0u32,id)).collect();\n'
        code+=src[src.index('    let resources: BTreeSet'):src.index('    let has_non_component_regions')]
        code+=src[src.index('    let link = match failures'):src.index('    let link = if p.resource_pages')]
        code+='    let link = if pages '+src[src.index('{\n        format!("exact_core_fetch::with_pages'):src.index('    let theme = if p.theme')]
        code=code.replace('p.fetches.is_empty()', 'empty')+'fetches'
    with p.open('a') as f: print(sig+'{'+code+'}',file=f)

def border_probe(copy,mixed):
    src=(copy/'predicates.rs').read_text()
    if mixed:
        body='crate::bridge::ffi::cl_border_roles(edits).unwrap()'
    else:
        # Retain the original default state and final reduction. Substitute
        # closed-value probe answers for calls into the theme/style parser.
        body=src[src.index('        let mut style_can_draw'):src.index('        for bid in node.bindings.iter()',src.index('        let mut style_can_draw'))]
        body+="""
        for &word in edits {
            let side=((word>>2)&3) as usize;
            match word&3 {
                0=>{style_can_draw[side]=word&16==0;style_always_inset[side]=word&32!=0;}
                1=>width_can_draw[side]=word&16==0,
                2=>{
                    color_always_literal[side]=word&16!=0 && word&32!=0;
                    color_literal_or_current[side]=word&64!=0;
                    color_role_free[side]=word&128!=0;
                }
                _=>text_always_literal=word&16!=0,
            }
        }
        """
        a=src.index('        for side in 0..4 {',src.index('        let mut style_can_draw'))
        body+=src[a:src.index('\n    }\n    false',a)]+'\nfalse'
    with (copy/'lib.rs').open('a') as f: print('pub fn border_test(edits:&[u32])->bool{'+body+'}',file=f)
