
fn history_svg(plan:&Plan)->bool{
    history_svg_input(plan).bytes(crate::history_ffi::ffi::web_scroll_scope,"scroll_svg")[2]!=0
}
