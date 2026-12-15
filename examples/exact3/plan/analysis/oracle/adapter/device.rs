fn run(op: u32, b: &[u8]) -> Vec<u8> {
    super::call(super::pa_device, op, b)
}
pub fn is_device_line(s: &str) -> bool {
    run(1, s.as_bytes())[0] != 0
}
pub fn granted(s: &str, name: &str) -> bool {
    let mut b = vec![];
    super::put(&mut b, name);
    b.extend(s.as_bytes());
    run(2, &b)[0] != 0
}
pub fn keeps_no_answers(s: &str) -> bool {
    run(3, s.as_bytes())[0] != 0
}
pub fn permissions_policy(s: &str) -> String {
    String::from_utf8(run(4, s.as_bytes())).unwrap()
}
pub fn device_grants(s: &str) -> Result<Vec<DeviceGrant<'_>>, Vec<String>> {
    let d = run(0, s.as_bytes());
    if d[0] == 1 {
        let mut errors = vec![];
        let mut b = &d[1..];
        while !b.is_empty() {
            errors.push(super::string(&mut b))
        }
        return Err(errors);
    }
    Ok(d[1..]
        .chunks_exact(9)
        .map(|a| {
            let i = super::word(&a[1..]);
            let n = super::word(&a[5..]);
            DeviceGrant {
                device: &DEVICES[a[0] as usize],
                purpose: &s[i..i + n],
            }
        })
        .collect())
}
