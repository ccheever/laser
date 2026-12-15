use exact_plan::Value;
include!("delivery_wire.rs");
fn run(op: u32, b: &[u8]) -> Vec<u8> {
    super::call(super::pa_delivery, op, b)
}
pub fn refuse_analysis(s: &str) -> Result<(), &'static str> {
    let b = run(0, s.as_bytes());
    if b.is_empty() {
        Ok(())
    } else {
        assert_eq!(b, REFUSAL.as_bytes());
        Err(REFUSAL)
    }
}
pub fn production(s: &str) -> bool {
    run(1, s.as_bytes())[0] != 0
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BuildAuthority(bool);
impl std::fmt::Debug for BuildAuthority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[derive(Debug)]
        enum Tag {
            Production,
            Development,
        }
        f.debug_tuple("BuildAuthority")
            .field(&[Tag::Production, Tag::Development][self.0 as usize])
            .finish()
    }
}
impl BuildAuthority {
    pub const PRODUCTION: Self = Self(false);
    #[cfg(any(test, feature = "dev-authority"))]
    #[cfg(pa_const_authority)]
    pub const fn development_linked() -> Self {
        Self(true)
    }
    #[cfg(pa_const_authority)]
    pub const fn is_development(self) -> bool {
        self.0
    }
    #[cfg(all(not(pa_const_authority), any(test, feature = "dev-authority")))]
    pub fn development_linked() -> Self {
        Self(run(6, &[1])[0] != 0)
    }
    #[cfg(not(pa_const_authority))]
    pub fn is_development(self) -> bool {
        run(6, &[self.0 as u8])[0] != 0
    }
}
pub fn development_admitted(s: Option<&str>, a: BuildAuthority) -> bool {
    run(
        2,
        &[&[a.0 as u8][..], s.unwrap_or_default().as_bytes()].concat(),
    )[0] != 0
}
fn list(mut b: &[u8]) -> Vec<String> {
    let mut a = vec![];
    while !b.is_empty() {
        a.push(super::string(&mut b))
    }
    a
}
fn decode(b: &[u8]) -> Delivery {
    let mut r = &b[18..];
    Delivery {
        seq: super::bits(b),
        embedded_seq: super::bits(&b[8..]),
        staged: b[16] != 0,
        version: super::string(&mut r),
        build_number: super::string(&mut r),
        compatibility_id: super::string(&mut r),
        store: super::string(&mut r).chars().next().unwrap(),
        stream: super::string(&mut r),
        sunset: (b[17] != 0).then_some(super::string(&mut r)),
        executors: list(super::get(&mut r)),
        interpreted: list(super::get(&mut r)),
    }
}
impl Default for Delivery {
    fn default() -> Self {
        decode(&run(3, &[]))
    }
}
impl Delivery {
    pub fn field(&self, name: &str) -> Option<Value> {
        super::value(&run(4, &args(self, name)))
    }
    pub fn with_compat(&self, json: &str) -> Delivery {
        decode(&run(5, &args(self, json)))
    }
}
