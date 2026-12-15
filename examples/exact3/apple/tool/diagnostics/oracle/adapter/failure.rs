use crate::diag_call;
use serde_json::to_vec;
fn capture(tag: u32, text: String) -> String {
    let mut v = vec![0; text.len()];
    let n = crate::diag_k::at_failure_new(tag, text.as_bytes(), &mut v).unwrap();
    assert_eq!(n as usize, text.len());
    String::from_utf8(v).unwrap()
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
        let errors: Vec<_> = errors.iter().map(ToString::to_string).collect();
        Self::Admission(diag_call(7, to_vec(&(errors, argv)).unwrap()))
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
    fn project(&self, argv: &[String]) -> Vec<u8> {
        match self {
            Self::Usage(id, m) => to_vec(&(m, argv, id.name, id.class, id.severity)),
            Self::Environment(m) | Self::Internal(m) => to_vec(&(m, argv)),
            Self::Findings(ds) | Self::Admission(ds) => to_vec(&(ds, argv)),
            Self::Compile(e) => to_vec(&(format!("{e:?}"), argv)),
        }
        .unwrap()
    }
    pub fn class(&self) -> Class {
        match crate::diag_k::at_failure_class(self.tag()).unwrap() {
            1 => Class::Finding,
            2 => Class::Usage,
            3 => Class::Environment,
            4 => Class::Internal,
            _ => panic!("invalid K class"),
        }
    }
    pub fn outcome(self) -> Outcome {
        self.outcome_of(std::env::args().collect())
    }
    pub fn outcome_of(self, argv: Vec<String>) -> Outcome {
        Outcome::refused(diag_call(self.tag(), self.project(&argv)))
    }
}
pub fn check_failed(m: impl Into<String>, argv: &[&str]) -> Diagnostic {
    diag_call(6, to_vec(&(m.into(), argv)).unwrap())
}
impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&diag_call::<String>(10 + self.tag(), self.project(&[])))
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
