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
    fn lookup(&self, mode: u32, name: &str) -> (ffi::OpSelection, Vec<u8>) {
        let mut data = Vec::new();
        let mut rows = Vec::new();
        let mut append = |key: &str, tag: u32, raw: &[u8], number: i64| {
            let lo = data.len() as u32;
            data.extend_from_slice(key.as_bytes());
            let start = data.len() as u32;
            data.extend_from_slice(raw);
            rows.push(ffi::OpBinding {
                lo,
                hi: start,
                tag,
                start,
                end: data.len().try_into().unwrap(),
                number,
            });
        };
        if mode == 2 {
            for (k, v) in &self.flags {
                append(k, 4, &[], i64::from(*v));
            }
        } else {
            for (k, v) in &self.args {
                match v {
                    None => append(k, 0, &[], 0),
                    Some(Arg::String(x)) => append(k, 1, x.as_bytes(), 0),
                    Some(Arg::Path(x)) => append(k, 2, x.as_os_str().as_bytes(), 0),
                    Some(Arg::Integer(x)) => append(k, 3, &[], *x),
                }
            }
        }
        let cwd = self.cwd.as_os_str().as_bytes();
        let mut out = vec![0; 10 * data.len() + cwd.len() + name.len() + self.verb.len() + 128];
        let sel = ffi::op_select(
            mode,
            self.verb.as_bytes(),
            name.as_bytes(),
            cwd,
            &data,
            &rows,
            &mut out,
        )
        .unwrap();
        out.truncate(sel.size as usize);
        if sel.error == 1 {
            std::panic::panic_any(String::from_utf8(out).unwrap());
        }
        assert_eq!(sel.error, 0);
        (sel, out)
    }
    pub fn flag(&self, name: &str) -> bool {
        self.lookup(2, name).0.number != 0
    }
    pub fn arg(&self, name: &str) -> Option<&Arg> {
        let r = self.lookup(3, name).0;
        self.args.values().nth(r.index as usize).unwrap().as_ref()
    }
    pub fn string(&self, name: &str) -> Option<&str> {
        let r = self.lookup(4, name).0;
        if r.tag == 0 {
            return None;
        }
        let Some(Arg::String(v)) = self.args.values().nth(r.index as usize).unwrap() else {
            unreachable!()
        };
        Some(v)
    }
    pub fn path(&self, name: &str) -> Option<PathBuf> {
        let (r, out) = self.lookup(5, name);
        (r.tag != 0).then(|| std::ffi::OsString::from_vec(out).into())
    }
    pub fn integer(&self, name: &str) -> Option<i64> {
        let r = self.lookup(6, name).0;
        (r.tag != 0).then_some(r.number)
    }
    pub fn input(&self) -> Value {
        serde_json::from_str(&run(1, false, &pack(self))).unwrap()
    }
}
impl Outcome {
    fn receive(mode: u32, s: &str) -> Self {
        let (result, text, findings, _, _): (Value, String, Vec<Diagnostic>, [(); 0], [(); 0]) =
            serde_json::from_str(&run(mode, false, s)).unwrap();
        Self {
            result,
            text,
            findings,
            next: Vec::new(),
            artifacts: Vec::new(),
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
        let (n, _, order) = call(8, strict, &json_text(ds).unwrap(), "");
        assert!(n > 0);
        Self::from_rank(order[0])
    }
    fn from_rank(rank: u32) -> Self {
        [
            Self::Pass,
            Self::Findings,
            Self::Usage,
            Self::Environment,
            Self::Internal,
        ][rank as usize]
    }
    pub fn exit_code(self) -> i32 {
        ffi::op_exit(self as u32).unwrap()
    }
    pub fn word(self) -> &'static str {
        let mut bytes = [0; 16];
        let n = ffi::op_word(self as u32, &mut bytes).unwrap();
        // Bind K's bytes to the borrowed static string required by the ABI.
        match &bytes[..n as usize] {
            b"pass" => "pass",
            b"findings" => "findings",
            b"usage" => "usage",
            b"environment" => "environment",
            b"internal" => "internal",
            _ => unreachable!(),
        }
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
        let s = json_text(&(
            verb,
            &o.result,
            &o.text,
            &o.findings,
            &o.next,
            &o.artifacts,
            &r,
        ))
        .unwrap();
        let (n, bytes, plan) = call(17, strict, &s, "");
        assert!(n > 0 && n as usize == bytes.len());
        let verdict = Verdict::from_rank(plan[1]);
        let mut next = o.next;
        let fixes: Vec<_> = o
            .findings
            .iter()
            .flat_map(every)
            .flat_map(|d| &d.fixes)
            .collect();
        for i in next.len()..plan[0] as usize {
            let f = fixes[plan[plan.len() - 1 - i] as usize];
            let Action::Command { argv } = &f.action else {
                unreachable!()
            };
            next.push(Next {
                argv: argv.clone(),
                why: f.title.clone(),
                applicability: f.applicability,
            });
        }
        Self {
            envelope: plan[2],
            verb: verb.map(str::to_owned),
            verdict,
            exit_code: verdict.exit_code(),
            result: o.result,
            findings: o.findings,
            next,
            artifacts: o.artifacts,
            receipt: r,
            text: o.text,
        }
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
