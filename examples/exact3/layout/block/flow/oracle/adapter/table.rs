fn align_wire(row:[u32;12])->u32 {
    lb_native::lb_flow_alignment(&row).unwrap()
}
fn dispatch_wire(tag:u32,row:[u32;12])->u32 {
    lb_native::lb_flow_dispatch(tag,&row).unwrap()
}
pub(crate) fn positioned_alignment(tag:u32,child:&BoxStyle,parent:&BoxStyle,width:U)
    ->Result<Option<StaticPositionRect>,LayoutRefusal>{
    use StaticAlignment::*;
    let align=match dispatch_wire(tag,align_args(2,child,parent)) {
        0=>return Ok(None),1=>Near,2=>Far,3=>Center,4=>SafeCenterNear,
        5=>SafeCenterFar,6=>SafeFar,7=>SafeNear,_=>unreachable!(),
    };
    Ok(Some(StaticPositionRect{size:LayoutSize{width,height:Z},align:[align,Near]}))
}
pub fn requests_alignment(child:&BoxStyle,parent:&BoxStyle)->bool {
    align_wire(align_args(0,child,parent))!=0
}
fn block_justify(tag:u32,child:&BoxStyle,parent:&BoxStyle)->Option<(Justify,bool)> {
    unpack_justify(dispatch_wire(tag,align_args(1,child,parent)))
}
fn aligned(s:&BoxStyle,text:&TextStyle,justify:Option<(Justify,bool)>)->bool {
    align_wire(aligned_args(s,text,justify))!=0
}
