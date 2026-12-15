// The contract vocabulary is a host-provided list of role spellings.
// The K declaration index matches qualified names and resolves aliases.
pub(super) fn role_bytes() -> Vec<u8> {
    let mut bytes = Vec::new();
    for role in contract_lower::forma_vocab().roles {
        bytes.push(role.system as u8);
        bytes.extend(u32::try_from(role.name.len()).unwrap().to_le_bytes());
        bytes.extend(role.name.as_bytes());
    }
    bytes
}

pub(super) fn restore(text: &str, name: &str, roles: &[u8]) -> Option<String> {
    let text = text.as_bytes();
    let count = usize::try_from(k::sw_restore_lines(text).unwrap()).unwrap();
    let mut packet = vec![0; text.len() + 40 * count + 256];
    let mut tmp = vec![0; packet.len() + 48 * count + name.len()];
    let mut dst = vec![0; text.len()];
    let mut lines = vec![0; 6 * count];
    let mut words = vec![0; text.len() + 1];
    let mut heads = vec![0; 2 * count + 1];
    let mut rows = vec![0; 8 * count];
    loop {
        let n = k::sw_restore(
            text,
            roles,
            name.as_bytes(),
            &mut lines,
            &mut words,
            &mut tmp,
            &mut packet,
            &mut heads,
            &mut rows,
            &mut dst,
        )
        .unwrap();
        match n {
            -1 => return None,
            -2 => {
                packet.resize(packet.len() * 2, 0);
                tmp.resize(tmp.len() * 2, 0);
            }
            _ => {
                dst.truncate(n as usize);
                return Some(String::from_utf8(dst).unwrap());
            }
        }
    }
}
