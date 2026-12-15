use super::*;
pub(super) fn args(w: &[u32], len: u32) -> Vec<Argument> {
    let mut v = vec![];
    let mut i = w[10] as usize;
    let end = i + len as usize;
    while i < end {
        let j = i + 2 + w[i + 1] as usize;
        v.push(match w[i] {
            0 => Argument::Unsigned(read64(&w[i + 2..])),
            1 => Argument::Float(w[i + 2]),
            2 => Argument::Owned(string(&w[i + 2..j])),
            _ => unreachable!(),
        });
        i = j;
    }
    v
}
fn code(w: &[u32]) -> &'static str {
    let s = rendered(|d| k::gi_display(w, d, true, 0).unwrap());
    [
        "E0400", "E0401", "E0402", "E0403", "E0404", "E0405", "E0406", "E0407", "E0410", "E0411",
        "E0412",
    ]
    .into_iter()
    .find(|c| *c == s)
    .unwrap()
}
pub(super) fn fragment(w: &[u32], fault: u32) -> Fragment {
    Fragment::new(
        rendered(|d| k::gi_display(w, d, false, fault).unwrap()),
        code(w),
        args(w, k::gi_fragment(w, fault).unwrap()),
    )
}
pub(super) fn deliver(w: &[u32]) -> ! {
    use exact_game_core::data::refusal::{raise_refusal, Refusal};
    let len = k::gi_delivery_args(w, cfg!(exact_input_seed_refusal)).unwrap();
    raise_refusal(Refusal {
        code: code(w),
        arguments: args(w, len),
    })
}
fn make(tag: u32, x: u64, y: u64, s: [&str; 4], fault: u32) -> Fragment {
    let [a, b, c, d] = s.map(str::as_bytes);
    let mut w = vec![0; 320 + a.len() + b.len() + c.len() + d.len()];
    assert_eq!(k::gi_refuse(&mut w, tag, x, y, a, b, c, d).unwrap(), tag);
    fragment(&w, fault)
}
impl BindingError {
    pub fn into_fragment(self) -> Fragment {
        self.fragment(0)
    }
    fn fragment(&self, f: u32) -> Fragment {
        match self {
            Self::UnknownControl(s) => make(402, 0, 0, [s, "", "", ""], f),
            Self::InvalidTarget(s) => make(406, 0, 0, [s, "", "", ""], f),
            Self::InvalidAxis(d, b) => make(if *d { 403 } else { 404 }, *b as u64, 0, [""; 4], f),
            Self::Ambiguous(p, a, b, c, d) => make(405, p.0.into(), 0, [a, b, c, d], f),
            Self::Parse(i, s) => make(407, *i as u64, 0, [s, "", "", ""], f),
        }
    }
    pub(crate) fn seeded_without_suggestion(self) -> Fragment {
        self.fragment(3)
    }
}
impl fmt::Display for BindingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        #[cfg(any(exact_delivery_refusals, exact_input_delivery_refusals))]
        if let Self::UnknownControl(s) = self {
            let mut w = vec![0; 320 + s.len()];
            assert_eq!(
                k::gi_refuse(&mut w, 402, 0, 0, s.as_bytes(), &[], &[], &[]).unwrap(),
                402
            );
            deliver(&w)
        }
        self.fragment(0).fmt(f)
    }
}
impl std::error::Error for BindingError {}
impl HubError {
    pub fn into_fragment(self) -> Fragment {
        self.fragment(0)
    }
    pub fn into_fragment_seeded(self, f: RefusalFault) -> Fragment {
        self.fragment(f as u32 + 1)
    }
    fn fragment(&self, f: u32) -> Fragment {
        match self {
            Self::Bindings(e) => e.fragment(f),
            Self::DuplicateConnection(id) => make(410, id.0, 0, [""; 4], f),
            Self::UnknownConnection(id) => make(411, id.0, 0, [""; 4], f),
            Self::OutOfOrder(a, b) => make(412, a.0, b.0, [""; 4], f),
        }
    }
}
impl fmt::Display for HubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fragment(0).fmt(f)
    }
}
impl std::error::Error for HubError {}
