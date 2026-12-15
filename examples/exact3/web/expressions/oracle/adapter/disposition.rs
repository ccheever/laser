fn disposition(row:usize)->Disposition {
    static TABLE:[std::sync::OnceLock<String>;124]=[const {std::sync::OnceLock::new()};124];
    let s=crate::expr_k::write(|d| crate::expr_k::web_expr_disposition(row as u32,d).unwrap()).unwrap();
    let tag=s.as_bytes()[0];
    let name=&TABLE[row].get_or_init(||s)[1..];
    match tag {
        0=>Disposition::Lowered(name),
        1=>Disposition::Elsewhere(name),
        2=>Disposition::Refused(name),
        _=>unreachable!()
    }
}
pub(crate) fn opcode(op:Opcode)->Disposition { disposition(op as usize) }
pub(crate) fn function(f:Stdlib)->Disposition { disposition(Opcode::ALL.len()+f as usize) }
