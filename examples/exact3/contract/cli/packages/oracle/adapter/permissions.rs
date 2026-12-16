use serde_json::Value;

pub(super) fn acyclic(permissions: &[Value]) -> Result<(), String> {
    let source = serde_json::to_vec(permissions).unwrap();
    let mut size = source.len().max(64);
    loop {
        let mut words = vec![0; size];
        let mut bytes = vec![0; size];
        let mut dst = vec![0; size];
        let n = cli_k::permissions::cli_acyclic(&source, &mut words, &mut bytes, &mut dst).unwrap();
        match n {
            -1 if size < u32::MAX as usize => size = size.saturating_mul(2).min(u32::MAX as usize),
            0 => return Ok(()),
            n if n > 0 => {
                dst.truncate(n as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            _ => panic!("invalid permission transport {n}"),
        }
    }
}
