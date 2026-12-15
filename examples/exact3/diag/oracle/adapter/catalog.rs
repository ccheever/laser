use crate::{part, run, string};
fn files(files: &[FixtureFile]) -> Vec<u8> {
    let mut out = vec![];
    for f in files {
        part(&mut out, f.path.as_bytes());
        part(&mut out, f.bytes);
    }
    out
}
fn pack(entries: &[Entry]) -> Vec<u8> {
    let mut out = vec![];
    for e in entries {
        for v in [
            e.id.name.as_bytes(),
            &files(e.input),
            e.record.as_bytes(),
            &files(e.repaired),
        ] {
            part(&mut out, v)
        }
    }
    out
}
pub fn find(name: &str) -> Option<&'static Entry> {
    let value = run(20, name.as_bytes(), &[])?;
    ENTRIES.get(std::str::from_utf8(&value).ok()?.parse::<usize>().ok()?)
}
pub fn show_files(f: &[FixtureFile]) -> String {
    string(17, &files(f), &[])
}
impl Entry {
    pub fn diagnostic(&self) -> Option<crate::Diagnostic> {
        serde_json::from_slice(&run(5, self.record.as_bytes(), &[])?).ok()
    }
    pub fn explain(&self) -> String {
        let metadata = crate::encode(&(
            self.id.class,
            self.id.severity,
            self.id.title,
            self.layer,
            self.rule,
        ));
        string(9, &pack(std::slice::from_ref(self)), &metadata)
    }
}
pub fn reference() -> String {
    string(8, &pack(ENTRIES), &[])
}
