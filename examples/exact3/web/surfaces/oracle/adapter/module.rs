pub fn emit_module_js(source: &str) -> String {
    if source.len() >= u32::MAX as usize {
        return String::from_utf8(emit_windows(source, 1 << 20)).unwrap();
    }
    let mut bytes = vec![0; source.len() + 1];
    let n = surfaces::web_emit_module_js(source.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}

fn span(store: &mut Vec<u8>, rows: &mut Vec<u32>, s: &[u8]) {
    rows.push(store.len().try_into().unwrap());
    rows.push(s.len().try_into().unwrap());
    store.extend_from_slice(s);
}

// The host lends UTF-8 windows. K finds each line and trim range,
// recognizes comments, and carries quote and escape state across calls.
fn emit_windows(source: &str, window: usize) -> Vec<u8> {
    let mut output = Vec::new();
    let mut state = [0; 5];
    let mut bounds = [0; 3];
    let mut dst = vec![0; window + 1];
    let mut cursor = 0;
    while cursor < source.len() {
        let end = source.floor_char_boundary((cursor + window).min(source.len()));
        let n = surfaces::web_surfaces_module_scan(
            &source.as_bytes()[cursor..end], cursor as u64, &mut bounds,
        ).unwrap();
        cursor += usize::try_from(n).unwrap();
        if bounds[2] == 0 && cursor < source.len() {
            continue;
        }
        let mut pos = bounds[0] as usize;
        let stop = bounds[1] as usize;
        loop {
            let end = source.floor_char_boundary((pos + window).min(stop));
            let next = source.as_bytes()[..stop].get(end).copied().unwrap_or(0);
            let n = surfaces::web_surfaces_module_part(
                &source.as_bytes()[pos..end], next, (end == stop) as u8, &mut state, &mut dst,
            ).unwrap();
            output.extend_from_slice(&dst[..usize::try_from(n).unwrap()]);
            pos = end;
            if pos == stop {
                break;
            }
        }
        bounds = [0; 3];
    }
    output
}

// A proper prefix returned here still exceeds every admissible length.
fn probe_bytes(field: &str) -> &[u8] {
    let limit = surfaces::web_surfaces_probe_bytes().unwrap() as usize;
    &field.as_bytes()[..field.floor_char_boundary(limit)]
}
