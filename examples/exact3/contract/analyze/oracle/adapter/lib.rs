mod generated;
mod wire;
use contract_syntax::{File, Span};
use contract_types::Checked;
pub use contract_types::{
    handler_accepts, handler_arity, handler_arity_message, handler_payload, is_handler, HANDLERS,
};
use wire::Doc;
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Analysis {}
fn run(op: u32, doc: &Doc) -> Vec<u8> {
    let mut n = doc.data.len();
    loop {
        let mut w = vec![0; n];
        let mut d = vec![0; n.max(512)];
        let result = generated::ffi::ca_run(op, &doc.data, &mut w, &mut d).expect("analysis trap");
        if result == u32::MAX {
            n = n.checked_mul(2).filter(|v|*v<=0xffff_fffc).expect("analysis workspace exceeds ABI limit");
            continue;
        }
        if result == u32::MAX-2 {panic!("analysis document exceeds ABI limit")}
        assert!(result as usize <= d.len(), "invalid analysis input");
        d.truncate(result as usize);
        if matches!(op,7|8) && d.first()==Some(&255) {
            panic!("{}",std::str::from_utf8(&d[1..]).unwrap());
        }
        return d;
    }
}
fn text(bytes: &mut &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap();
    let s = String::from_utf8(bytes[..end].iter().map(|&b| if b==254 {0} else {b}).collect()).unwrap();
    *bytes = &bytes[end + 1..];
    s
}
fn errors(op: u32, d: &Doc) -> Vec<AnalyzeError> {
    let data = run(op, d);
    let mut bytes = &data[..];
    let mut errors: Vec<AnalyzeError> = vec![];
    while !bytes.is_empty() {
        let id = text(&mut bytes);
        let span = d.spans[u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize];
        bytes = &bytes[4..];
        let message = text(&mut bytes);
        if id.is_empty() {
            errors.last_mut().unwrap().related.push(Related {
                span,
                note: message,
            });
        } else {
            let id = *IDS.iter().find(|s| **s == id).unwrap();
            errors.push(AnalyzeError {
                id,
                span,
                message,
                related: vec![],
            });
        }
    }
    errors
}
pub fn check(ck: &Checked<'_>) -> Result<Analysis, AnalyzeError> {
    if let Some(e) = errors(8, &Doc::checked(ck)).pop() {
        Err(e)
    } else {
        Ok(Analysis {})
    }
}
pub fn check_all(ck: &Checked<'_>) -> Result<Analysis, Vec<AnalyzeError>> {
    let e = errors(7, &Doc::checked(ck));
    if e.is_empty() {
        Ok(Analysis {})
    } else {
        Err(e)
    }
}
pub fn warnings(ck: &Checked<'_>) -> Vec<AnalyzeError> {
    send_assigned(ck)
}
pub fn send_assigned(ck: &Checked<'_>) -> Vec<AnalyzeError> {
    errors(5, &Doc::expanded(ck.file, &ck.expanded))
}
pub fn read_after_assign(ck: &Checked<'_>) -> Vec<AnalyzeError> {
    errors(3, &Doc::expanded(ck.file, &ck.expanded))
}
pub fn check_routes_root(f: &File, root: bool) -> Result<(), AnalyzeError> {
    if let Some(e) = errors(root as u32, &Doc::file(f)).pop() {
        Err(e)
    } else {
        Ok(())
    }
}
#[cfg(test)]
mod gates;
#[cfg(test)]
mod rereads;
pub fn check_surface_arguments(
    f: &File,
    m: &std::collections::BTreeMap<String, Vec<String>>,
) -> Result<(), Vec<AnalyzeError>> {
    let e = errors(9, &Doc::surfaces(f, m));
    if e.is_empty() {
        Ok(())
    } else {
        Err(e)
    }
}
pub fn check_properties(
    c: &contract_syntax::Component,
    fns: &[contract_syntax::FnDecl],
    ps: &[contract_syntax::PropertyDecl],
) -> Vec<AnalyzeError> {
    let mut d = Doc::new();
    d.open(255, "", Span::point(1, 1));
    d.functions(fns);
    d.component(5, c);
    d.close();
    d.add_properties(ps);
    errors(11, &d)
}
pub fn resource_clock_warnings(f: &File) -> Vec<AnalyzeError> {
    errors(12, &Doc::file(f))
}
fn word(bytes: &mut &[u8]) -> usize {
    let value = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    *bytes = &bytes[4..];
    value as usize
}
pub fn chord_codes(chord: &str) -> (Vec<&str>, Vec<String>) {
    let data = run(13, &Doc::chord(chord));
    let mut b = &data[..];
    let mods = (0..word(&mut b))
        .map(|_| {
            let a = word(&mut b);
            let z = word(&mut b);
            &chord[a..z]
        })
        .collect();
    let mut codes = vec![];
    while !b.is_empty() {
        codes.push(text(&mut b))
    }
    (mods, codes)
}
pub fn declares_shortcuts(f: &File) -> bool {
    run(14, &Doc::file(f))[0] != 0
}
pub fn check_windows_shortcuts(f: &File) -> Vec<AnalyzeError> {
    errors(15, &Doc::file(f))
}
pub fn check_shortcut_keys(f: &File, m: &wire::Bound) -> Vec<AnalyzeError> {
    errors(16, &Doc::world(f, m))
}
pub mod footprint;
pub use footprint::*;
mod suggestions;
mod tables;
pub use suggestions::*;
impl std::fmt::Display for AnalyzeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut doc = Doc::new();
        doc.open(255, self.id, self.span);
        doc.leaf(1, &self.message, self.span);
        for r in &self.related {
            doc.leaf(2, &r.note, r.span)
        }
        doc.close();
        f.write_str(std::str::from_utf8(&run(23, &doc)).unwrap())
    }
}

// Test-driver entry points for the private passes. The stock driver
// builds their original implementations in a separate module.
pub fn test_pass(op:u32,data:&[u8],spans:&[Span])->Vec<AnalyzeError>{
    let mut d=Doc::new();
    d.data=data.to_vec();
    d.spans=spans.to_vec();
    errors(op,&d)
}
pub fn test_later(data:&[u8])->bool{
    let mut d=Doc::new();
    d.data=data.to_vec();
    !run(10,&d).is_empty()
}
