use crate::vp;
pub(crate) fn paint_guard(plan:&Plan,document:bool,painted:Option<&Reads>)->Checked<String> {
    let all=Reads::of(plan);
    let reads=painted.unwrap_or(&all);
    let mut text=String::new();
    let mut m=Vec::new();
    let mut ranges=Vec::new();
    let whole=vp::facts(reads,true,&mut m,&mut text,&mut ranges);
    vp::emit_mapped(14,vp::mask(reads)|((document as u32)<<10),whole,&text,"",&m,&ranges, || reference_paint_guard(plan,document,painted))
}

pub(super) fn viewport_comparison(opcode:exact_plan::Opcode,constant:&Constant,input:&str)->Checked<String>{
    let mut m=Vec::new();
    let mut text=String::new();
    vp::comparison(&mut m,&mut text,0,opcode,constant,0);
    vp::emit(13,0,0,input,&text,&m, || reference_viewport_comparison(opcode,constant,input))
}
