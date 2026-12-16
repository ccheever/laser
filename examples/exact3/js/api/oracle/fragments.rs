// The binding counts bytes in u32, including the output. For long messages
// ask K for its literal bytes and field positions, then lend each UTF-8 field
// to K in bounded pieces. Only the template contains slots. A byte 1 or 2 in
// a field is ordinary user data, including at a fragment boundary.
fn format_parts(
    first: &str,
    second: &str,
    render: impl Fn(&[u8], &[u8], &mut [u8]) -> Result<u32, k::LaserError>,
) -> Option<String> {
    const CHUNK: usize = 65536;
    let size = first.len().checked_add(second.len())?;
    if size <= CHUNK {
        let mut bytes = vec![0; size + 256];
        let n = render(first.as_bytes(), second.as_bytes(), &mut bytes).ok()? as usize;
        if n > bytes.len() {
            return None;
        }
        bytes.truncate(n);
        return String::from_utf8(bytes).ok();
    }
    let mut template = [0; 256];
    let n = render(&[1], &[2], &mut template).ok()? as usize;
    let mut output = Vec::new();
    output.try_reserve_exact(size.checked_add(n)?).ok()?;
    for &byte in template.get(..n)? {
        let mut field = match byte {
            1 => first,
            2 => second,
            _ => {
                output.push(byte);
                continue;
            }
        };
        while !field.is_empty() {
            let at = field.floor_char_boundary(CHUNK);
            let (part, rest) = field.split_at(at);
            if k::base_validate(part.as_bytes()).ok()? != part.len() as u64 {
                return None;
            }
            output.extend_from_slice(part.as_bytes());
            field = rest;
        }
    }
    String::from_utf8(output).ok()
}
