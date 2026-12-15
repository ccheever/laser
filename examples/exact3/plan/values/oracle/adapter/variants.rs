// The enum and str_value! remain ABI declarations. The generated K calls
// choose representations and return the range for each borrowed payload.
impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::str(s)
    }
}
impl From<String> for Value {
    fn from(s: String) -> Self {
        Self::str(&s)
    }
}
impl From<Str> for Value {
    fn from(s: Str) -> Self {
        match InlineStr::new(s.as_str()) {
            Some(x) => Self::InlineStr(x),
            None => Self::HeapStr(HeapStr(s)),
        }
    }
}
impl Default for Value {
    fn default() -> Self {
        Self::construct(4, vec![])
    }
}

struct Loan<'a> {
    tag: u32,
    words: [u64; 2],
    bytes: &'a str,
    shared: Option<&'a Str>,
}
impl Value {
    fn parts(&self) -> (u32, u64, &str, Option<&Str>) {
        match self {
            Self::Number(n) => (0, n.to_bits(), "", None),
            Self::Bool(b) => (1, *b as u64, "", None),
            Self::HeapStr(s) => (2, s.0.key(), s.0.as_str(), Some(&s.0)),
            Self::InlineStr(s) => (3, 0, s.as_str(), None),
            Self::Unit => (4, 0, "", None),
            Self::Option(x) => (5, x.is_some() as u64, "", None),
            Self::List(x) => (6, x.addr() as u64, "", None),
            Self::Record(x) => (7, x.addr() as u64, "", None),
        }
    }
    fn loan(&self) -> Loan<'_> {
        let (kind, key, bytes, shared) = self.parts();
        let mut words = [0; 2];
        let tag = k::plan_values_project(kind, key, bytes.as_bytes(), &mut words).unwrap();
        assert_ne!(tag, 255);
        static PROJECTED: std::sync::Once = std::sync::Once::new();
        PROJECTED.call_once(|| eprintln!("K value projection ran"));
        Loan {
            tag,
            words,
            bytes,
            shared,
        }
    }
    fn construct(kind: u32, values: Vec<Self>) -> Self {
        let input = match kind {
            4 => vec![],
            5 => tx::input(&values[0]),
            _ => tx::items(&values),
        };
        let selected = k::plan_values_construct(kind, &input).unwrap();
        assert_eq!(
            usize::try_from(selected & u64::from(u32::MAX)).unwrap(),
            values.len()
        );
        match selected >> 32 {
            4 => Self::Unit,
            5 => Self::Option(Some(Rc::new(values.into_iter().next().unwrap()))),
            6 => Self::List(values.into()),
            7 => Self::Record(values.into()),
            _ => unreachable!(),
        }
    }
}
#[allow(missing_docs)]
impl Value {
    pub const NONE: Self = Self::Option(None);
    pub fn str(s: &str) -> Self {
        match InlineStr::new(s) {
            Some(x) => Self::InlineStr(x),
            None => Self::HeapStr(HeapStr(s.into())),
        }
    }
    pub fn str_shared_for_tests(s: &str) -> Self {
        Self::HeapStr(HeapStr(s.into()))
    }
    pub fn text(&self) -> &str {
        self.as_str().unwrap_or_default()
    }
    pub fn text_len(&self) -> usize {
        let p = self.loan();
        match p.tag {
            2 | 3 => usize::try_from(p.words[0]).unwrap(),
            _ => 0,
        }
    }
    pub fn is_str(&self) -> bool {
        self.as_str().is_some()
    }
    pub fn to_shared_str(&self) -> Option<Str> {
        let p = self.loan();
        match p.tag {
            2 => p.shared.cloned(),
            3 => Some(Str::from(&p.bytes[..usize::try_from(p.words[0]).unwrap()])),
            _ => None,
        }
    }
    pub fn same_str(a: &Self, b: &Self) -> bool {
        let (t, x, s, _) = a.parts();
        let (u, y, r, _) = b.parts();
        k::plan_values_same(t, x, s.as_bytes(), u, y, r.as_bytes()).unwrap()
    }
    pub fn str_strong_count(&self) -> Option<usize> {
        let p = self.loan();
        match p.tag {
            2 => p.shared.map(Str::strong_count),
            _ => None,
        }
    }
    pub fn str_identity(&self) -> Option<u64> {
        let p = self.loan();
        match p.tag {
            2 | 3 => Some(p.words[1]),
            _ => None,
        }
    }
    pub fn some(v: Self) -> Self {
        Self::construct(5, vec![v])
    }
    pub fn record(v: Vec<Self>) -> Self {
        Self::construct(7, v)
    }
    pub fn list(v: Vec<Self>) -> Self {
        Self::construct(6, v)
    }
    pub fn as_number(&self) -> Option<f64> {
        let p = self.loan();
        (p.tag == 0).then(|| f64::from_bits(p.words[0]))
    }
    pub fn as_bool(&self) -> Option<bool> {
        let p = self.loan();
        (p.tag == 1).then_some(p.words[0] != 0)
    }
    pub fn as_str(&self) -> Option<&str> {
        let p = self.loan();
        match p.tag {
            2 | 3 => Some(&p.bytes[..usize::try_from(p.words[0]).unwrap()]),
            _ => None,
        }
    }
}
