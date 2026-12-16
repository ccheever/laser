
// Copying between K's JSON tree and the crate's public types, field by field,
// with no serde derive (R10). K decides every value; this code only moves it.
// `FromK` panics when K's reply does not have the shape the type needs, which
// fails the test that asked. oracle/adapter/build.py writes the impls for the
// crate's own structs and enums from their stock declarations.
pub trait FromK: Sized {
    fn from_k(v: Value) -> Self;
}
pub trait ToK {
    fn to_k(&self) -> Value;
}
pub fn field<T: FromK>(v: &mut Value, key: &str) -> T {
    match v.get_mut(key) {
        Some(x) => T::from_k(x.take()),
        None => panic!("K reply lacks `{key}`: {v}"),
    }
}
impl FromK for Value {
    fn from_k(v: Value) -> Self {
        v
    }
}
impl ToK for Value {
    fn to_k(&self) -> Value {
        self.clone()
    }
}
impl FromK for String {
    fn from_k(v: Value) -> Self {
        match v {
            Value::String(s) => s,
            v => panic!("K reply: expected a string, got {v}"),
        }
    }
}
impl ToK for String {
    fn to_k(&self) -> Value {
        Value::String(self.clone())
    }
}
impl ToK for str {
    fn to_k(&self) -> Value {
        Value::String(self.to_owned())
    }
}
impl<T: ToK + ?Sized> ToK for &T {
    fn to_k(&self) -> Value {
        (**self).to_k()
    }
}
// The answer's `&'static str` fields hold one of K's fixed spellings.
impl FromK for &'static str {
    fn from_k(v: Value) -> Self {
        let s = String::from_k(v);
        [
            "full",
            "stub",
            "file",
            "absent",
            "directory",
            "holds",
            "fails",
            "unmeasured",
        ]
        .into_iter()
        .find(|x| *x == s)
        .unwrap_or_else(|| panic!("K reply: unknown word {s:?}"))
    }
}
impl FromK for usize {
    fn from_k(v: Value) -> Self {
        v.as_u64().unwrap_or_else(|| panic!("K reply: expected a count, got {v}")) as usize
    }
}
impl ToK for usize {
    fn to_k(&self) -> Value {
        Value::from(*self as u64)
    }
}
impl FromK for bool {
    fn from_k(v: Value) -> Self {
        v.as_bool().unwrap_or_else(|| panic!("K reply: expected a boolean, got {v}"))
    }
}
impl ToK for bool {
    fn to_k(&self) -> Value {
        Value::Bool(*self)
    }
}
// A path is a string, or the bytes of one that is not UTF-8 (Unix).
impl FromK for std::path::PathBuf {
    fn from_k(v: Value) -> Self {
        use std::os::unix::ffi::OsStringExt;
        match v {
            Value::Array(_) => std::ffi::OsString::from_vec(Vec::<u8>::from_k(v)).into(),
            v => String::from_k(v).into(),
        }
    }
}
impl FromK for u8 {
    fn from_k(v: Value) -> Self {
        v.as_u64().and_then(|n| u8::try_from(n).ok()).unwrap_or_else(|| panic!("K reply: expected a byte, got {v}"))
    }
}
impl ToK for Path {
    fn to_k(&self) -> Value {
        crate::host::os_value(self.as_os_str())
    }
}
impl ToK for std::path::PathBuf {
    fn to_k(&self) -> Value {
        self.as_path().to_k()
    }
}
impl<T: FromK> FromK for Option<T> {
    fn from_k(v: Value) -> Self {
        if v.is_null() {
            None
        } else {
            Some(T::from_k(v))
        }
    }
}
impl<T: ToK> ToK for Option<T> {
    fn to_k(&self) -> Value {
        self.as_ref().map_or(Value::Null, ToK::to_k)
    }
}
impl<T: FromK> FromK for Vec<T> {
    fn from_k(v: Value) -> Self {
        match v {
            Value::Array(items) => items.into_iter().map(T::from_k).collect(),
            v => panic!("K reply: expected an array, got {v}"),
        }
    }
}
impl<T: ToK> ToK for [T] {
    fn to_k(&self) -> Value {
        Value::Array(self.iter().map(ToK::to_k).collect())
    }
}
impl<T: ToK> ToK for Vec<T> {
    fn to_k(&self) -> Value {
        self.as_slice().to_k()
    }
}
impl<A: FromK, B: FromK> FromK for (A, B) {
    fn from_k(v: Value) -> Self {
        match v {
            Value::Array(items) if items.len() == 2 => {
                let mut items = items.into_iter();
                (A::from_k(items.next().unwrap()), B::from_k(items.next().unwrap()))
            }
            v => panic!("K reply: expected a pair, got {v}"),
        }
    }
}
impl<A: ToK, B: ToK> ToK for (A, B) {
    fn to_k(&self) -> Value {
        Value::Array(vec![self.0.to_k(), self.1.to_k()])
    }
}
impl<T: FromK> FromK for std::collections::BTreeMap<String, T> {
    fn from_k(v: Value) -> Self {
        match v {
            Value::Object(map) => map.into_iter().map(|(k, x)| (k, T::from_k(x))).collect(),
            v => panic!("K reply: expected an object, got {v}"),
        }
    }
}
impl FromK for exact_diag::Range {
    fn from_k(mut v: Value) -> Self {
        exact_diag::Range {
            file: field(&mut v, "file"),
            start: field(&mut v, "start"),
            end: field(&mut v, "end"),
            line: field(&mut v, "line"),
            column: field(&mut v, "column"),
        }
    }
}
impl ToK for exact_diag::Range {
    fn to_k(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("file".into(), self.file.to_k());
        m.insert("start".into(), self.start.to_k());
        m.insert("end".into(), self.end.to_k());
        m.insert("line".into(), self.line.to_k());
        m.insert("column".into(), self.column.to_k());
        Value::Object(m)
    }
}
// The findings of exact-cli's envelope, from K's diagnostic JSON.
fn kv_word<T: Copy>(v: Value, words: &[(&str, T)]) -> T {
    let s = String::from_k(v);
    words
        .iter()
        .find(|(w, _)| *w == s)
        .unwrap_or_else(|| panic!("K reply: unknown word {s:?}"))
        .1
}
impl FromK for exact_diag::Class {
    fn from_k(v: Value) -> Self {
        use exact_diag::Class::*;
        kv_word(v, &[("finding", Finding), ("usage", Usage), ("environment", Environment), ("internal", Internal)])
    }
}
impl FromK for exact_diag::Severity {
    fn from_k(v: Value) -> Self {
        use exact_diag::Severity::*;
        kv_word(v, &[("error", Error), ("warning", Warning)])
    }
}
impl FromK for exact_diag::Applicability {
    fn from_k(v: Value) -> Self {
        use exact_diag::Applicability::*;
        kv_word(v, &[("machine-applicable", MachineApplicable), ("possibly-wrong", PossiblyWrong), ("none", None)])
    }
}
impl FromK for exact_diag::Related {
    fn from_k(mut v: Value) -> Self {
        exact_diag::Related { range: field(&mut v, "range"), note: field(&mut v, "note") }
    }
}
impl FromK for exact_diag::HostFact {
    fn from_k(mut v: Value) -> Self {
        exact_diag::HostFact { host: field(&mut v, "host"), fact: field(&mut v, "fact") }
    }
}
impl FromK for exact_diag::Replacement {
    fn from_k(mut v: Value) -> Self {
        exact_diag::Replacement { start: field(&mut v, "start"), end: field(&mut v, "end"), text: field(&mut v, "text") }
    }
}
impl FromK for exact_diag::FileEdit {
    fn from_k(mut v: Value) -> Self {
        exact_diag::FileEdit {
            file: field(&mut v, "file"),
            revision: field(&mut v, "revision"),
            replacements: field(&mut v, "replacements"),
        }
    }
}
impl FromK for exact_diag::Action {
    fn from_k(mut v: Value) -> Self {
        match String::from_k(v["kind"].take()).as_str() {
            "edit" => exact_diag::Action::Edit { files: field(&mut v, "files") },
            "command" => exact_diag::Action::Command { argv: field(&mut v, "argv") },
            k => panic!("K reply: unknown action {k:?}"),
        }
    }
}
impl FromK for exact_diag::Fix {
    fn from_k(mut v: Value) -> Self {
        exact_diag::Fix {
            title: field(&mut v, "title"),
            applicability: field(&mut v, "applicability"),
            action: field(&mut v, "action"),
        }
    }
}
impl FromK for exact_diag::Diagnostic {
    fn from_k(mut v: Value) -> Self {
        exact_diag::Diagnostic {
            id: field(&mut v, "id"),
            class: field(&mut v, "class"),
            severity: field(&mut v, "severity"),
            message: field(&mut v, "message"),
            range: field(&mut v, "range"),
            lost: field(&mut v, "lost"),
            expected: field(&mut v, "expected"),
            actual: field(&mut v, "actual"),
            related: field(&mut v, "related"),
            host_fact: field(&mut v, "host_fact"),
            fixes: field(&mut v, "fixes"),
            doc: field(&mut v, "doc"),
            consequences: field(&mut v, "consequences"),
        }
    }
}
