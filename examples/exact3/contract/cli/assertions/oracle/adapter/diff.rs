use crate::vnext::prefix;
fn slot_message(before:&[(String,Value)], after:&[(String,Value)], diff:bool) -> String {
    let a=slot_bytes(before);
    let b=slot_bytes(after);
    let mut stack=vec![0;(2*a.len().max(b.len())).min(u32::MAX as usize)];
    let mut dst=vec![0;128];
    loop {
        let n=cli_k::cli_format_snapshot(&a,&b,diff,&mut stack,&mut dst).unwrap();
        if n == -1 {
            dst.resize(crate::vnext::grow_loan(dst.len(),0),0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
fn format_snapshot(slots:&[(String,Value)]) -> String {
    slot_message(&[],slots,false)
}
fn format_slot_diff(before:&[(String,Value)],after:&[(String,Value)]) -> String {
    slot_message(before,after,true)
}
