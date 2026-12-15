use super::{place_input::Loan, Collections};
use contract_syntax::{Expanded, File};
fn observe(f: &File, x: &Expanded, c: &Collections) {
    let v = Loan::new(c, x, f);
    let (id, msg) = match super::check_placements(c, x, f) {
        Ok(()) => (0, String::new()),
        Err(e) => {
            assert_eq!(e.id, "type-collection-window");
            (
                v.sites.iter().position(|&s| s == e.span).unwrap() as u32 + 1,
                e.message,
            )
        }
    };
    crate::harvest::record("placements", &v.p, &v.pool, "", "", "", id, msg.as_bytes())
}
pub(crate) fn visit(f: &File) {
    let mut c = Collections::default();
    c.reads.extend(f.names.collection_reads());
    let (called, _) = contract_syntax::inline::calls::expand_file(f);
    let (mut x, _) = contract_syntax::expand_checked(&called, false);
    observe(f, &x, &c);
    if c.reads.is_empty() {
        return;
    }
    for it in &mut x.instances {
        it.span = None;
    }
    observe(f, &x, &c);
    let (x, _) = contract_syntax::inline::expand_checked_for_verification(&called);
    observe(f, &x, &c)
}
