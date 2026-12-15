from geo import wrap
def wire(body,replace):
    if replace:
        return replace(body,"resolve_line_flex","""
let d=s_line_in(line,capacity,growing,a);
let mut q=s_targets(line);
if !flex_k::fx_s_distribute(&d,&mut q).unwrap(){return None;}
for (it,x) in line.iter_mut().zip(q.chunks_exact(5)){
    it.target=s_unit(x[0]);
    it.frozen=x[1]!=0;
    it.through=f64::from_bits(x[2] as u64|((x[3] as u64)<<32));
    it.viol_sign=x[4] as i8;
}
Some(())""")
    return wrap(body,"resolve_line_flex",0,"let mut d=s_line_in(line,capacity,growing,a);d.extend(s_targets(line));",
        "let mut q=vec![answer.is_some() as u32];q.extend(s_targets(line));save_s(22,&d,&q);")
