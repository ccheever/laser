"""Compile private functions alongside the linked public library."""
def carried(code):
    def item(token):
        a=code.index(token)
        return code[a:code.index('\n}',a)+2]+'\n'
    functions=['remove_table_key','merge_sides','diff_node_sides','remove_rows','button_policy','video_props','native_view_payload','parse_keyboard_event',
               'range_bounds_from_props','sanitize_range_value','shortcut_prop','markdown_text',
               'markdown(','image_edges','image_is_lazy','progress_valued_state']
    bodies=item('pub(super) struct VideoRow')+item('fn video_flags(')
    bodies+=''.join(item(('pub(crate) ' if f in functions[-3:] else 'pub(super) ')+'fn '+f) for f in functions)
    # The full scene Material type needs an exact_native build. Take the
    # original gap closure and group selection as a smaller private oracle.
    return bodies+'''
pub fn spacing(display:u32, direction:u32,r:i32,c:i32,v:f64)->(u32,f32) {
    use exact_core::scene_delta::columns::{Kind,link,Value};
    use exact_core::scene_delta::Operand;
    use exact_core::style_ir::{Display,FlexDirection,StyleValue,ComputedStyle};
    use exact_core_plan::vocab::PropId;
    let mut s=exact_core::CoreSession::new(1);
    s.set_layout_factory(Some(exact_core_layout::driver_all_without_inline));
    const LINK: exact_core::scene_delta::columns::Link=link(|_,_| unreachable!());
    let id=s.turn(|t|{
        let id=t.create_text("")?;
        t.set_column(&LINK,id,PropId::GlassGroup as u16,Kind::Float,Some(Operand::Number(v)))?;
        Ok(id)
    }).unwrap();
    let set=s.reader().get(id).unwrap().properties.carried();
    let mut style=ComputedStyle::default();
    style.display=match display { 3=>Display::Grid, 1=>Display::Flex, _=>Display::Block };
    style.flex_direction=if direction==0 {FlexDirection::Row} else {FlexDirection::Column};
    style.gap=[StyleValue::Length(r),StyleValue::Length(c)];
    let computed_style=Some(&style);
'''+code[code.index('    let resolve_auto_gap ='):code.index('    let button_style = if kind')]+'''
    (group,group_spacing)
}
'''
