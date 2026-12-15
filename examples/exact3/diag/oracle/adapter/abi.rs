mod k {
    include!(env!("BINDINGS"));
}
fn run(op: u32, s: &[u8], aux: &[u8]) -> Option<Vec<u8>> {
    let mut size = 65536 + s.len() + aux.len();
    loop {
        let mut out = vec![0; size];
        let n = k::dg_run(
            op,
            s,
            aux,
            &mut vec![0; size / 2],
            &mut vec![0; size],
            &mut out,
        )
        .unwrap();
        if n == u64::MAX {
            size = size.checked_mul(2)?;
            continue;
        }
        if n >> 32 != 0 {
            return None;
        }
        out.truncate(n as usize);
        return Some(out);
    }
}
fn string(op: u32, s: &[u8], aux: &[u8]) -> String {
    String::from_utf8(run(op, s, aux).unwrap()).unwrap()
}
fn part(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    out.extend(bytes)
}
fn take<'a>(data: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    let result = &data[4..4 + n];
    *data = &data[4 + n..];
    result
}
fn text(data: &mut &[u8]) -> String {
    String::from_utf8(take(data).to_owned()).unwrap()
}
