fn align_wire(row:[u32;12])->u32 {
    lb_native::lb_flow_alignment(&row).unwrap()
}
pub(crate) static ALIGNMENT: Alignment = Alignment {
    block: block_justify,
    positioned: |child,parent,width| {
        use StaticAlignment::*;
        let align=match align_wire(align_args(2,child,parent)) {
            0=>return Ok(None),1=>Near,2=>Far,3=>Center,4=>SafeCenterNear,
            5=>SafeCenterFar,6=>SafeFar,7=>SafeNear,_=>unreachable!(),
        };
        Ok(Some(StaticPositionRect{size:LayoutSize{width,height:Z},align:[align,Near]}))
    },
    offset: |j,start,spare| U::from_raw(align_wire(offset_args(j,start,spare)) as i32),
};
pub fn requests_alignment(child:&BoxStyle,parent:&BoxStyle)->bool {
    align_wire(align_args(0,child,parent))!=0
}
fn block_justify(child:&BoxStyle,parent:&BoxStyle)->Option<(Justify,bool)> {
    unpack_justify(align_wire(align_args(1,child,parent)))
}
fn aligned(s:&BoxStyle,text:&TextStyle,justify:Option<(Justify,bool)>)->bool {
    align_wire(aligned_args(s,text,justify))!=0
}
