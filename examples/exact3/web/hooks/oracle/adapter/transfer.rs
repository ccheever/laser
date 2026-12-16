// Transport for text fields that can outgrow a single u32 slice. Keep
// even worst-case escaped chunks well within the ABI. The bridge tests
// build this same module with a 32-byte window.
pub(crate) mod transfer {
    use super::{k, write};

    pub const WINDOW: usize = 64 * 1024 * 1024;

    pub fn split(s: &str) -> (&str, &str) {
        s.split_at(s.floor_char_boundary(WINDOW))
    }

    pub fn copy(mut s: &str, into: &mut String) {
        while !s.is_empty() {
            let (chunk, rest) = split(s);
            let bytes = write(|d| k::web_hooks_owned(chunk.as_bytes(), false, d)).unwrap();
            into.push_str(&bytes);
            s = rest;
        }
    }

    // K can inspect a property and its following byte across the cut.
    // Ask it for the output of the shared suffix as well, so the host
    // needs no knowledge of the spelling or size of the replacement.
    pub fn owned(mut s: &str, audit: bool) -> String {
        let render = |x: &str| write(|d| k::web_hooks_owned(x.as_bytes(), audit, d)).unwrap();
        if s.len() <= WINDOW {
            return render(s);
        }
        let mut out = String::new();
        while !s.is_empty() {
            let (prefix, rest) = split(s);
            let overlap = &rest[..rest.ceil_char_boundary(16)];
            let piece = render(&s[..prefix.len() + overlap.len()]);
            let suffix = render(overlap);
            out.push_str(piece.strip_suffix(&suffix).unwrap());
            s = rest;
        }
        out
    }

    pub fn textarea(mut s: &str) -> String {
        let emit =
            |x: &str| write(|d| k::web_control_emit(0, 0, 0, x.as_bytes(), &[], &[], d)).unwrap();
        let (first, rest) = split(s);
        let mut out = emit(first);
        s = rest;
        while !s.is_empty() {
            let (chunk, rest) = split(s);
            // The extra plain byte puts this chunk in continuation
            // position. Only the first call can see a leading newline.
            let part = emit(&format!("x{chunk}"));
            out.push_str(part.strip_prefix('x').unwrap());
            s = rest;
        }
        out
    }

    // For verbatim insertions K emits the layout with one-byte field
    // references. Neither the inputs nor their contents are scanned for
    // references. Only the fixed K output contains transport tags.
    pub fn expand(layout: &str, a: &str, b: &str) -> String {
        let mut out = String::new();
        let mut start = 0;
        for (i, tag) in layout.bytes().enumerate() {
            if tag == 1 || tag == 2 {
                out.push_str(&layout[start..i]);
                copy(if tag == 1 { a } else { b }, &mut out);
                start = i + 1;
            }
        }
        out.push_str(&layout[start..]);
        out
    }
}
