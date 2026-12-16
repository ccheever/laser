use crate::{diag_k, grow, text_credit, PIECE};
use exact_diag::{Action, Applicability, Fix};

// K validates and copies the message in windows cut where K's lossy cut
// says, so a message of any length is constructed as Rust constructs it.
fn capture(tag: u32, text: String) -> String {
    let bytes = text.as_bytes();
    let mut v = vec![0; bytes.len()];
    let mut at = 0;
    loop {
        let end = bytes.len().min(at + PIECE);
        let cut = at + diag_k::at_lossy_cut(&bytes[at..end], end == bytes.len()).unwrap() as usize;
        assert!(cut > at || bytes.is_empty(), "K refused a {}-byte window", end - at);
        let n = diag_k::at_failure_new(tag, &bytes[at..cut], &mut v[at..cut]).unwrap();
        assert_eq!(n as usize, cut - at);
        at = cut;
        if at == bytes.len() {
            return String::from_utf8(v).unwrap();
        }
    }
}
fn written(mut size: usize, mut call: impl FnMut(&mut [u8]) -> u32) -> String {
    loop {
        let mut v = vec![0; size];
        let n = call(&mut v);
        if n != u32::MAX {
            assert!(n as usize <= size);
            v.truncate(n as usize);
            return String::from_utf8(v).unwrap();
        }
        size = grow(size);
    }
}
fn compiler(e: &contract::CompileError, debug: bool) -> String {
    let (bytes, words) = compile_fields(e);
    written(256 + bytes.len(), |d| {
        diag_k::at_compile_format(&bytes, &words, debug, d).unwrap()
    })
}
fn from_rank(rank: u32) -> Class {
    match rank {
        1 => Class::Finding,
        2 => Class::Usage,
        3 => Class::Environment,
        4 => Class::Internal,
        _ => panic!("invalid K rank"),
    }
}
fn packet(tag: u32, id: Option<Id>, text: &str, argv: Vec<String>) -> Diagnostic {
    let refusal = text_credit(text.len());
    let text = refusal.as_deref().unwrap_or(text);
    let (name, rank, level) = match id {
        None => ("", 0, 0),
        Some(id) => (id.name, id.class as u32 + 1, id.severity as u32),
    };
    let mut fields = [0; 8];
    let all = written(256 + text.len() + name.len() * 2, |d| {
        diag_k::at_failure_packet(
            tag,
            name.as_bytes(),
            text.as_bytes(),
            rank,
            level,
            &mut fields,
            d,
        )
        .unwrap()
    });
    assert!(!all.is_empty());
    let part = |i: usize| all[fields[i] as usize..fields[i + 1] as usize].to_owned();
    Diagnostic {
        id: all[..fields[0] as usize].to_owned(),
        class: from_rank(fields[6]),
        severity: match fields[7] {
            0 => Severity::Error,
            1 => Severity::Warning,
            _ => unreachable!(),
        },
        message: part(0),
        range: None,
        lost: Some(part(1)),
        expected: None,
        actual: None,
        related: vec![],
        host_fact: None,
        fixes: vec![Fix {
            title: part(2),
            applicability: Applicability::None,
            action: Action::Command { argv },
        }],
        doc: part(3),
        consequences: vec![],
    }
}
impl Failure {
    pub fn usage(id: Id, m: impl Into<String>) -> Self {
        Self::Usage(id, capture(0, m.into()))
    }
    pub fn environment(m: impl Into<String>) -> Self {
        Self::Environment(capture(1, m.into()))
    }
    pub fn finding(m: impl Into<String>, argv: &[&str]) -> Self {
        Self::Findings(vec![check_failed(m, argv)])
    }
    pub fn compilation_refusals(errors: Vec<contract::CompileError>, argv: &[&str]) -> Self {
        Self::Admission(
            errors
                .iter()
                .map(|e| {
                    packet(
                        7,
                        None,
                        &compiler(e, false),
                        argv.iter().map(|a| a.to_string()).collect(),
                    )
                })
                .collect(),
        )
    }
    fn tag(&self) -> u32 {
        match self {
            Self::Usage(..) => 0,
            Self::Environment(_) => 1,
            Self::Findings(_) => 2,
            Self::Admission(_) => 3,
            Self::Internal(_) => 4,
            Self::Compile(_) => 5,
        }
    }
    pub fn class(&self) -> Class {
        from_rank(diag_k::at_failure_class(self.tag()).unwrap())
    }
    pub fn outcome(self) -> Outcome {
        self.outcome_of(std::env::args().collect())
    }
    pub fn outcome_of(self, argv: Vec<String>) -> Outcome {
        let tag = self.tag();
        Outcome::refused(match self {
            Self::Findings(ds) | Self::Admission(ds) => {
                let (b, r) = list_fields(&ds);
                let count = diag_k::at_failure_list(tag, &b, &r, false, &mut []).unwrap();
                assert_eq!(count as usize, ds.len());
                ds
            }
            Self::Usage(id, m) => vec![packet(tag, Some(id), &m, argv)],
            Self::Environment(m) | Self::Internal(m) => vec![packet(tag, None, &m, argv)],
            Self::Compile(e) => vec![packet(tag, None, &compiler(&e, true), argv)],
        })
    }
}
pub fn check_failed(m: impl Into<String>, argv: &[&str]) -> Diagnostic {
    packet(
        6,
        None,
        &m.into(),
        argv.iter().map(|a| a.to_string()).collect(),
    )
}
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = self.tag();
        let text = match self {
            Self::Findings(ds) | Self::Admission(ds) => {
                let (b, r) = list_fields(ds);
                written(b.len() + 64, |d| {
                    diag_k::at_failure_list(tag, &b, &r, true, d).unwrap()
                })
            }
            Self::Compile(e) => packet(tag, None, &compiler(e, true), vec![]).message,
            Self::Usage(_, m) | Self::Environment(m) | Self::Internal(m) => capture(tag, m.clone()),
        };
        f.write_str(&text)
    }
}
impl From<String> for Failure {
    fn from(m: String) -> Self {
        Self::Internal(capture(4, m))
    }
}
impl From<&str> for Failure {
    fn from(m: &str) -> Self {
        Self::Internal(capture(4, m.into()))
    }
}
impl From<Failure> for String {
    fn from(f: Failure) -> Self {
        f.to_string()
    }
}
