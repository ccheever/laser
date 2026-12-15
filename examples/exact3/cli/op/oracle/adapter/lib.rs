include!(concat!(env!("K_ABI"), "/op.rs"));
use serde_json::{json, to_string as json_text, value::RawValue};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
fn call(mode: u32, strict: bool, s: &str, key: &str) -> (u32, Vec<u8>, Vec<u32>) {
    let mut dst = vec![0; 8 * s.len() + 256];
    let mut order = vec![0; s.len() + 4];
    let n = ffi::op_run(
        mode,
        strict,
        s.as_bytes(),
        key.as_bytes(),
        &mut vec![0; s.len()],
        &mut vec![0; 4 * s.len() + 4],
        &mut order,
        &mut dst,
    )
    .unwrap();
    dst.truncate(n as usize);
    (n, dst, order)
}
fn run(mode: u32, strict: bool, s: &str) -> String {
    let (n, dst, _) = call(mode, strict, s, "");
    assert!(n > 0 && n as usize == dst.len());
    String::from_utf8(dst).unwrap()
}
fn path_bytes(cwd: &[u8], path: &[u8], display: bool) -> Vec<u8> {
    let mut out = vec![0; cwd.len() + 3 * path.len() + 1];
    let n = ffi::op_path(cwd, path, display, &mut out).unwrap() as usize;
    assert!(n <= out.len());
    out.truncate(n);
    out
}
fn display(p: &PathBuf) -> String {
    String::from_utf8(path_bytes(&[], p.as_os_str().as_bytes(), true)).unwrap()
}
impl Request {
    fn lookup(&self, mode: u32, name: &str) -> Vec<u8> {
        let (n, dst, _) = call(mode, false, &pack(self), name);
        if n == u32::MAX - 2 {
            let kind = if mode == 2 { "flag" } else { "argument" };
            panic!(
                "`{}` asked for {kind} `--{name}`, which its row does not declare",
                self.verb
            );
        }
        if n == u32::MAX - 1 {
            let other = self.args[name].as_ref().unwrap();
            let ty = ["a string", "a path", "an integer"][mode as usize - 4];
            panic!("`--{name}` is declared {other:?}, not {ty}");
        }
        assert!(n > 0 && n as usize == dst.len());
        dst
    }
    pub fn flag(&self, name: &str) -> bool {
        serde_json::from_slice(&self.lookup(2, name)).unwrap()
    }
    pub fn arg(&self, name: &str) -> Option<&Arg> {
        if self.lookup(3, name) == b"null" {
            return None;
        }
        self.args[name].as_ref()
    }
    pub fn string(&self, name: &str) -> Option<&str> {
        if self.lookup(4, name) == b"null" {
            return None;
        }
        let Some(Arg::String(s)) = &self.args[name] else {
            unreachable!()
        };
        Some(s)
    }
    pub fn path(&self, name: &str) -> Option<PathBuf> {
        if self.lookup(5, name) == b"null" {
            return None;
        }
        let Some(Arg::Path(p)) = &self.args[name] else {
            unreachable!()
        };
        Some(
            std::ffi::OsString::from_vec(path_bytes(
                self.cwd.as_os_str().as_bytes(),
                p.as_os_str().as_bytes(),
                false,
            ))
            .into(),
        )
    }
    pub fn integer(&self, name: &str) -> Option<i64> {
        serde_json::from_slice(&self.lookup(6, name)).unwrap()
    }
    pub fn input(&self) -> Value {
        serde_json::from_str(&run(1, false, &pack(self))).unwrap()
    }
}
impl Outcome {
    fn receive(mode: u32, s: &str) -> Self {
        let (result, text, findings, next, artifacts) =
            serde_json::from_str(&run(mode, false, s)).unwrap();
        Self {
            result,
            text,
            findings,
            next,
            artifacts,
        }
    }
    pub fn new(result: Value, text: impl Into<String>) -> Self {
        Self::receive(9, &json_text(&(result, text.into())).unwrap())
    }
    pub fn refused(findings: Vec<Diagnostic>) -> Self {
        Self::receive(10, &json_text(&findings).unwrap())
    }
}
impl Default for Outcome {
    fn default() -> Self {
        Self::receive(11, "[]")
    }
}
impl Verdict {
    pub fn of(ds: &[Diagnostic], strict: bool) -> Self {
        serde_json::from_str::<(Self, i32)>(&run(8, strict, &json_text(ds).unwrap()))
            .unwrap()
            .0
    }
    pub fn exit_code(self) -> i32 {
        ffi::op_exit(self as u32).unwrap()
    }
    pub fn word(self) -> &'static str {
        static WORDS: std::sync::OnceLock<[String; 5]> = std::sync::OnceLock::new();
        &WORDS.get_or_init(|| {
            std::array::from_fn(|i| {
                let mut dst = vec![0; 16];
                let n = ffi::op_word(i as u32, &mut dst).unwrap();
                dst.truncate(n as usize);
                String::from_utf8(dst).unwrap()
            })
        })[self as usize]
    }
}
impl Serialize for Verdict {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.word())
    }
}
pub fn every(d: &Diagnostic) -> Box<dyn Iterator<Item = &Diagnostic> + '_> {
    let (n, _, order) = call(16, false, &json_text(&[d]).unwrap(), "");
    assert!(n > 0 && n as usize <= order.len() / 3);
    let mut refs = vec![d];
    for j in 1..n as usize {
        let parent = refs[order[3 * j + 1] as usize];
        refs.push(&parent.consequences[order[3 * j + 2] as usize]);
    }
    Box::new(refs.into_iter())
}
impl Envelope {
    pub fn new(verb: Option<&str>, o: Outcome, r: Receipt, strict: bool) -> Self {
        let s = json_text(&(verb, o.result, o.text, o.findings, o.next, o.artifacts, r)).unwrap();
        let mut e: Self = serde_json::from_str(&run(0, strict, &s)).unwrap();
        e.text = serde_json::from_str(&run(7, strict, &s)).unwrap();
        e
    }
}
macro_rules! projected{
    ($ty:ty,$mode:literal,$($field:ident),+)=>{
        impl Serialize for $ty{
            fn serialize<S:serde::Serializer>(&self,s:S)->Result<S::Ok,S::Error>{
                let input=json_text(&($(&self.$field,)+)).map_err(serde::ser::Error::custom)?;
                RawValue::from_string(run($mode,false,&input)).map_err(serde::ser::Error::custom)?.serialize(s)
            }
        }
    }
}
projected!(Next, 12, argv, why, applicability);
projected!(Artifact, 13, path, revision, bytes);
projected!(Receipt, 14, tool, version, argv, input, elapsed_ms);
projected!(
    Envelope, 15, envelope, verb, verdict, exit_code, result, findings, next, artifacts, receipt
);
