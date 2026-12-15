fn label(tag: u32) -> &'static str {
    // Reify the &'static str ABI without any adapter-owned spelling table.
    static LABELS: [std::sync::OnceLock<String>; 12] = [const { std::sync::OnceLock::new() }; 12];
    let mut dst = [0; 17];
    let n = ffi::tui_label(tag, &mut dst).unwrap() as usize;
    let s = std::str::from_utf8(&dst[..n]).unwrap();
    let value = LABELS[tag as usize].get_or_init(|| s.to_string());
    assert_eq!(s, value);
    value
}

impl ReloadPhase {
    pub fn as_str(self) -> &'static str {
        label(self as u32)
    }

    pub fn parse(s: &str) -> Self {
        [
            Self::Idle,
            Self::Compiling,
            Self::Staged,
            Self::WaitingForMatch,
            Self::Applying,
            Self::Error,
        ][ffi::tui_phase(s.as_bytes()).unwrap() as usize]
    }
}

impl OverlayMode {
    pub fn as_str(self) -> &'static str {
        label(6 + self as u32)
    }

    pub fn parse_strict(s: &str) -> Result<Self, String> {
        let mut dst = vec![0; 64];
        loop {
            let code = ffi::tui_overlay(s.as_bytes(), &mut dst).unwrap();
            match code {
                0..=2 => return Ok([Self::Auto, Self::ErrorsOnly, Self::Off][code as usize]),
                0xfffffffe => dst.resize(2 * dst.len(), 0),
                n => {
                    dst.truncate((n - 3) as usize);
                    return Err(String::from_utf8(dst).unwrap());
                }
            }
        }
    }
}

impl ReloadDiagnostic {
    pub fn format_one_line(&self) -> String {
        let file = self.file.as_deref().unwrap_or("");
        let mask = u32::from(self.file.is_some())
            | (u32::from(self.line.is_some()) << 1)
            | (u32::from(self.column.is_some()) << 2)
            | (u32::from(self.fix.is_some()) << 3);
        let mut dst = vec![0; file.len() + self.id.len() + self.message.len() + 32];
        let n = ffi::tui_diagnostic(
            mask,
            file.as_bytes(),
            self.line.unwrap_or_default(),
            self.column.unwrap_or_default(),
            self.id.as_bytes(),
            self.message.as_bytes(),
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()
    }
}

pub fn current_stub_profile() -> &'static str {
    label(9 + ffi::tui_profile(cfg!(feature = "net"), cfg!(feature = "sqlite")).unwrap())
}
