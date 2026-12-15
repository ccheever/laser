impl std::fmt::Display for CanvasError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (tag, reason, cap) = match self {
            Self::Malformed(s) => (0, s.as_str(), 0),
            Self::Unsupported(s) => (1, *s, 0),
            Self::Exhausted(s) => (2, *s, 0),
            Self::Over(s, cap) => (3, *s, *cap),
        };
        let size = reason.len().checked_add(256).ok_or(std::fmt::Error)?;
        if !cp_fits(size as u64).map_err(|_| std::fmt::Error)? {
            return Err(std::fmt::Error);
        }
        let mut bytes = vec![0; size];
        let n = cp_display(tag, reason.as_bytes(), cap, &mut bytes).map_err(|_| std::fmt::Error)?;
        f.write_str(std::str::from_utf8(&bytes[..n as usize]).map_err(|_| std::fmt::Error)?)
    }
}
impl std::error::Error for CanvasError {}

fn error(code: u32, h: &[u64], source: &str) -> CanvasError {
    use CanvasError::*;
    if code >= 40 {
        // Const strings are required by the Rust interface.
        static REASONS: [std::sync::OnceLock<String>; 91] =
            [const { std::sync::OnceLock::new() }; 91];
        let reason = REASONS[code as usize].get_or_init(|| {
            let mut bytes = [0; 256];
            let n = cp_error(h, code, &[], &mut bytes).unwrap();
            String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
        });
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
    let Some(size) = name
        .len()
        .checked_add(256)
        .filter(|&n| cp_fits(n as u64).unwrap())
    else {
        return error(90, h, "");
    };
    let mut dst = vec![0; size];
    let n = cp_error(h, code, name.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    Malformed(String::from_utf8(dst).unwrap())
}
