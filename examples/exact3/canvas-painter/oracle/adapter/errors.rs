impl std::fmt::Display for CanvasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (tag, reason, cap) = match self {
            Self::Malformed(s) => (0, s.as_str(), 0),
            Self::Unsupported(s) => (1, *s, 0),
            Self::Exhausted(s) => (2, *s, 0),
            Self::Over(s, cap) => (3, *s, *cap),
        };
        let mut bytes = vec![0; reason.len() + 256];
        let n = cp_display(tag, reason.as_bytes(), cap, &mut bytes).map_err(|_| std::fmt::Error)?;
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).map_err(|_| std::fmt::Error)?)
    }
}
impl std::error::Error for CanvasError {}

fn error(code: u32, h: &[u64], source: &str) -> CanvasError {
    use CanvasError::*;
    if code >= 40 {
        // Const strings are required by the Rust interface.
        let reason = REASONS[code as usize];
        return match code {
            40..=49 => Unsupported(reason),
            61 => Over(reason, IMAGE_BYTES),
            62 => Over(reason, BLUR_SAMPLES),
            _ => Exhausted(reason),
        };
    }
    let quoted;
    let name = if code == 32 {
        quoted = format!("{source:?}");
        quoted.as_str()
    } else {
        Op::from_code(h[13] as u32).map_or("", |op| op.name())
    };
    let mut dst = vec![0; name.len() + 256];
    let n = cp_error(h, code, name.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    Malformed(String::from_utf8(dst).unwrap())
}
