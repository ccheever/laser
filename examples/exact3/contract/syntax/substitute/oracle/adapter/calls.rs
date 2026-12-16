use crate::su_codec::*;
use crate::*;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
include!("constants.rs");
pub fn size(body: &[Stmt]) -> usize {
    let mut w = Input::new(9);
    w.p[6] = w.put(&body.to_vec());
    w.invoke().p[16] as usize
}
pub fn shown(name: &str) -> &str {
    &name[..su::cs_su_shown(name.as_bytes()).unwrap() as usize]
}
#[derive(Debug, Clone, PartialEq)]
pub struct Ambiguous {
    pub span: Span,
    pub name: String,
    pub what: &'static str,
    pub owner: String,
    pub declared: Span,
}
impl Ambiguous {
    pub const ID: &'static str = AMBIGUOUS;
    pub fn message(&self) -> String {
        let mut w = Input::new(12);
        let fields = [
            self.span.write(&mut w),
            self.name.write(&mut w),
            self.what.to_string().write(&mut w),
            self.owner.write(&mut w),
            self.declared.write(&mut w),
        ];
        w.p[6] = narrow(w.row(124, 0, &fields));
        w.run()
    }
}
pub fn ambiguous(file: &File) -> Vec<Ambiguous> {
    let mut w = Input::new(11);
    w.p[6] = w.file(file);
    let d = w.invoke();
    d.get::<Vec<u32>>(d.p[16])
        .into_iter()
        .map(|id| {
            let what = match d.get::<String>(d.field(id, 2)).as_str() {
                "action" => "action",
                "action prop" => "action prop",
                "injected action" => "injected action",
                _ => unreachable!(),
            };
            Ambiguous {
                span: d.get(d.field(id, 0)),
                name: d.get(d.field(id, 1)),
                what,
                owner: d.get(d.field(id, 3)),
                declared: d.get(d.field(id, 4)),
            }
        })
        .collect()
}
pub fn expand_file(file: &File) -> (Cow<'_, File>, Vec<SyntaxError>) {
    let mut w = Input::new(13);
    w.p[6] = w.file(file);
    w.p[7] = w.writes(file);
    let d = w.invoke();
    let mut out = Cow::Borrowed(file);
    if d.p[21] != 0 {
        d.expanded(out.to_mut());
    }
    (out, d.errors())
}
pub(super) fn resolve(
    actions: &mut [Action],
    _records: &BTreeSet<String>,
    file: &File,
    curried_args: &mut BTreeMap<String, (Expr, super::Owner)>,
    errors: &mut Vec<SyntaxError>,
) {
    let mut w = Input::new(14);
    w.p[6] = w.put(&actions.to_vec());
    w.p[7] = w.writes(file);
    let d = w.invoke();
    actions.clone_from_slice(&d.get::<Vec<Action>>(d.p[16]));
    let keep: Vec<String> = d.get(d.p[23]);
    curried_args.retain(|k, _| keep.contains(k));
    errors.extend(d.errors());
}
pub fn hygiene(actions: &mut [Action], _records: &BTreeSet<String>) {
    let mut w = Input::new(10);
    w.p[6] = w.put(&actions.to_vec());
    actions.clone_from_slice(&w.run::<Vec<Action>>());
}
