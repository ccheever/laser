pub(crate) fn message(tag: u32, fields: &[&str]) -> String {
    let mut d = vec![0; 128 + fields.iter().map(|s| s.len()).sum::<usize>()];
    let f = |i: usize| fields.get(i).copied().unwrap_or("").as_bytes();
    let n = device_ffi::at_devices_message(tag, f(0), f(1), f(2), f(3), &mut d).unwrap();
    d.truncate(n as usize);
    String::from_utf8(d).unwrap()
}

fn output(data: &[u8], trim: bool) -> String {
    let mut d = vec![0; data.len() * 3];
    let n = device_ffi::at_simctl_output(data, trim, &mut d).unwrap();
    d.truncate(n as usize);
    String::from_utf8(d).unwrap()
}
