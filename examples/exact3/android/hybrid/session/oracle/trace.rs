use crate::ah_trace::{emit, words};
fn narrow(x: &[u32]) -> Vec<u8> {
    x.iter().flat_map(|x| x.to_le_bytes()).collect()
}
pub(crate) fn admit(tag: u32, x: &[u32], result: Result<bool, &String>) {
    let out = match result {
        Ok(b) => vec![b as u8],
        Err(msg) => msg.as_bytes().to_vec(),
    };
    emit(tag, &narrow(x), &out);
}
pub(crate) fn route(op: u32, x: [u64; 5], v: u64) {
    emit(op + 10, &words(&x), &v.to_le_bytes());
}
pub(crate) fn target(s: &Snapshot, r: u64, id: u32, g: u32, submit: bool) -> bool {
    let t = Target::new(r, id, g);
    let result = s.accepts_target(&t) && (!submit || s.field_accepts_submit(id));
    let (a, b) = owner(s, r, id, g, submit);
    let mut x = narrow(&a);
    x.extend(words(&b));
    emit(3, &x, &[result as u8]);
    result
}
pub(crate) fn finish(kind: u64, v: Verdict, pump: u64, value: bool) -> bool {
    route(
        6,
        [kind, v as u64, cfg!(exact_local_calls) as u64, 0, 0],
        pump | value as u64,
    );
    value
}
