impl Causes {
    /// All bits of a nonempty cause are set.
    pub fn has(self, other: Causes) -> bool {
        port_canvas::ffi::canvas_causes_has(self.0, other.0).unwrap()
    }
    /// Combined flags.
    pub fn with(self, other: Causes) -> Causes {
        Causes(port_canvas::ffi::canvas_causes_with(self.0, other.0).unwrap())
    }
    /// No causes.
    pub fn is_empty(self) -> bool {
        port_canvas::ffi::canvas_causes_is_empty(self.0).unwrap()
    }
    fn words(self, one: bool) -> Vec<&'static str> {
        let mut b = [0; 64];
        let n = port_canvas::ffi::canvas_causes_names(self.0, one, &mut b).unwrap();
        std::str::from_utf8(&b[..n as usize])
            .unwrap()
            .split_terminator(',')
            .map(|word| Self::NAMES.iter().copied().find(|s| *s == word).unwrap())
            .collect()
    }
    /// First cause.
    pub fn primary(self) -> &'static str {
        self.words(true)[0]
    }
    /// Cause names.
    pub fn names(self) -> Vec<&'static str> {
        self.words(false)
    }
}
impl std::fmt::Display for DrawError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (dom, name, message) = match self {
            Self::Dom(d) => (true, d.name, d.message.as_str()),
            Self::Message(m) => (false, "", m.as_str()),
        };
        let mut buf = vec![0; name.len() + message.len() + 2];
        let n = port_canvas::ffi::canvas_error(dom, name.as_bytes(), message.as_bytes(), &mut buf)
            .unwrap();
        f.write_str(std::str::from_utf8(&buf[..n as usize]).unwrap())
    }
}
