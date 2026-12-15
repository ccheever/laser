// A fixture for the private call writer. Supply already resolved
// dependencies, lexical values and lowering results at the sibling seams.
use std::cell::RefCell;
use std::collections::BTreeMap;

struct Facts {
    tx_constant_derives: BTreeMap<u32, String>,
    derive_functions: RefCell<BTreeMap<u32, String>>,
    tx_split: bool,
    release_single_session: bool,
    development: bool,
}
#[derive(Default)]
struct Scope {
    turns: bool,
    page: bool,
    ordered: bool,
}
impl Scope {
    fn owner(&self, _: &Plan, _: Option<usize>) -> Result<Scope, String> {
        Ok(Scope::default())
    }
    fn at_arm(_: &Plan, _: usize) -> Scope {
        Scope::default()
    }
    fn shift(&self) -> u32 {
        2
    }
    fn values(&self, p: &Plan) -> Vec<String> {
        if let Some(t) = &p.text {
            return vec![t.clone()];
        }
        vec!["v".into(), "i".into()]
    }
}
#[derive(Clone)]
struct Row {
    owner: Option<usize>,
    unsettled: bool,
    body: usize,
    name: usize,
}
struct Plan {
    text: Option<String>,
    derives: Vec<Row>,
    slots: Vec<Row>,
    resource_pages: Vec<()>,
    facts: Facts,
    flags: u32,
}
impl Plan {
    fn code(&self, _: usize) {}
    fn str(&self, _: usize) -> &str {
        "label"
    }
}
struct PageProjection {
    resource: usize,
    field: usize,
}
fn page_derive(p: &Plan, _: usize) -> Option<PageProjection> {
    (p.flags & 128 != 0).then_some(PageProjection {
        resource: 2,
        field: 3,
    })
}
#[derive(PartialEq)]
enum Opcode {
    LoadItem,
    LoadIndex,
    Field,
    Str,
    Number,
    Bool,
    None,
    Some,
    Return,
    LoadDerive,
    LoadSlot,
}
struct Op {
    op: Opcode,
    args: [u64; 3],
}
fn instructions(_: ()) -> impl Iterator<Item = Result<Op, ()>> {
    [Opcode::LoadItem, Opcode::Return]
        .into_iter()
        .map(|op| Ok(Op { op, args: [0; 3] }))
}
fn string_checks(_: &Plan, _: usize) -> bool {
    false
}
fn lazy_input(_: &Plan, _: u32) -> bool {
    false
}
fn inputs(_: &Plan, _: usize, _: &Scope) -> Result<Vec<String>, String> {
    Ok(vec!["s0".into(), "v".into()])
}
fn slots(_: &Plan) -> &[u32] {
    &[0, 1, 2, 3]
}
mod routes {
    pub fn joined(p: &super::Plan) -> bool {
        p.flags & 2 != 0
    }
}
mod expr {
    pub fn indexed(p: &super::Plan) -> bool {
        p.flags & 4 != 0
    }
    pub fn capture_thunk(_: &super::Plan, _: &super::Row) -> bool {
        false
    }
    pub fn lower(p: &super::Plan, _: usize, _: &super::Scope) -> Result<String, String> {
        Ok(p.text.clone().unwrap_or_else(|| "v".into()))
    }
}
mod resource {
    pub fn guarded(p: &super::Plan, _: Option<usize>) -> bool {
        p.flags & 32 != 0
    }
    pub fn quote(s: &str) -> String {
        format!("{s:?}")
    }
}
mod active {
    pub fn access(_: &super::Plan, _: usize, _: super::Opcode) -> Vec<u32> {
        vec![1, 3]
    }
}
mod shapes {
    pub fn inputs(_: &super::Plan, _: &super::Scope, v: Vec<String>) -> String {
        format!("[{}]", v.join(","))
    }
}
fn emit(op: &str, id: u32, flags: u32, text: &str) {
    let bytes = text
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    println!("{op}\t{id}\t{flags}\t{bytes}");
}
fn main() {
    #[cfg(writers)]
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated();
    }
    for base in [0, 1, 3, 7] {
        for extra in [0, 16, 32, 64, 96] {
            run(base + extra, 12);
        }
    }
    run(8, 0);
    run(128, 0);
}
fn reference(flags: u32, id: u32, text: Option<String>) -> (String, Option<String>) {
    let owner = (flags & 1 != 0).then_some(0);
    let row = Row {
        owner,
        unsettled: false,
        body: 0,
        name: 0,
    };
    let mut tx_constant_derives = BTreeMap::new();
    if flags & 8 != 0 {
        tx_constant_derives.insert(id, text.clone().unwrap_or_else(|| "v".into()));
    }
    let p = Plan {
        text,
        flags,
        derives: vec![row.clone(); 13],
        slots: vec![
            Row {
                owner: Some(0),
                ..row
            };
            4
        ],
        resource_pages: vec![],
        facts: Facts {
            tx_split: flags & 16 != 0,
            development: flags & 64 != 0,
            release_single_session: false,
            tx_constant_derives,
            derive_functions: RefCell::default(),
        },
    };
    let value = call(&p, id, &Scope::default()).unwrap();
    assert_eq!(value, call(&p, id, &Scope::default()).unwrap());
    (value, p.facts.derive_functions.into_inner().remove(&id))
}

fn run(flags: u32, id: u32) {
    let (value, definition) = reference(flags, id, None);
    emit(
        "call",
        id,
        if flags == 128 { 16 } else { flags & 15 },
        &value,
    );
    if let Some(def) = definition.as_ref() {
        emit("definition", id, flags, def);
    };
}
