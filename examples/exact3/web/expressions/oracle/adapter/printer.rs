use crate::expr_k as k;
pub(crate) fn print(form:&str, args:&[impl AsRef<str>])->String {
    let mut data=Vec::new();
    for arg in args {
        let s=arg.as_ref();
        data.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
        data.extend_from_slice(s.as_bytes());
    }
    k::write(|dst|k::web_expr_print(form.as_bytes(),&data,dst).unwrap()).unwrap()
}
pub(crate) fn conditional(condition:&str,yes:&str,no:&str)->String {
    k::write(|dst|k::web_expr_conditional(condition.as_bytes(),yes.as_bytes(),no.as_bytes(),dst).unwrap()).unwrap()
}
pub(crate) fn primitive_arity(op:Opcode)->Option<usize> {
    std::num::NonZeroU32::new(k::web_expr_arity(op as u32).unwrap()).map(|n|n.get() as usize)
}
pub(crate) fn primitive(op:Opcode,args:&[impl AsRef<str>],scalar:bool)->String {
    let right=args.get(1).map(|s|s.as_ref()).unwrap_or("");
    k::write(|dst|k::web_expr_primitive(op as u32,scalar,args[0].as_ref().as_bytes(),right.as_bytes(),dst).unwrap()).unwrap()
}
pub(crate) fn page_read(op:Opcode,id:u32)->Option<String> {
    k::write(|dst|k::web_expr_page(op as u32,id,dst).unwrap())
}
