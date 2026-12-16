// The printers only copy these arguments, sometimes more than once or
// in sorted order. Retain the header they inspect (windowEach, value:,
// min:, or the 14-byte script start). Give K a handle for each tail.
// The marker is longer than any retained header. Even a one-byte field
// gets a handle, so adjacent fields cannot synthesize another marker.
// Decode the template once, never scanning an expanded tail for handles.
fn fields(
    args: &[&str],
    quoted: &[usize],
    render: impl FnOnce(&[&str]) -> Checked<String>,
) -> Checked<String> {
    if args.iter().map(|s| s.len()).sum::<usize>() <= PART {
        return render(args);
    }
    const MARK: &str = "\u{e001}resource-field-reference:";
    let mut short = Vec::with_capacity(args.len());
    let mut tails = Vec::with_capacity(args.len());
    for (i, s) in args.iter().enumerate() {
        let mut cut = if quoted.contains(&i) {
            0
        } else {
            s.len().min(16)
        };
        while !s.is_char_boundary(cut) {
            cut -= 1;
        }
        tails.push(&s[cut..]);
        short.push(if s.is_empty() {
            String::new()
        } else {
            format!("{}{MARK}{i:016x}", &s[..cut])
        });
    }
    let template = render(&short.iter().map(String::as_str).collect::<Vec<_>>())?;
    let mut result = String::new();
    let mut rest = template.as_str();
    while let Some((before, handle)) = rest.split_once(MARK) {
        result.push_str(before);
        let i = usize::from_str_radix(&handle[..16], 16).map_err(|e| e.to_string())?;
        if quoted.contains(&i) {
            let encoded = quote_parts(tails[i], PART);
            result.push_str(&encoded[1..encoded.len() - 1]);
        } else {
            result.push_str(tails[i]);
        }
        rest = &handle[16..];
    }
    result.push_str(rest);
    Ok(result)
}

fn packed(args: &[&str], mut fill: impl FnMut(&[u8], &mut [u8]) -> i64) -> Checked<String> {
    fields(args, &[], |values| {
        let data = pack(values);
        draft(data.len() + 128, |dst| fill(&data, dst))
    })
}
