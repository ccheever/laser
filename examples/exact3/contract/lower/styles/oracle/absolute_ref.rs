// The pinned method runs unchanged. Only its component and class services
// are fixture data, including an explicit class resolution error.
use contract_syntax::{Attr, Expr, Node, Span};

mod input {
    include!("absolute_input.rs");
}
struct Component {
    view: Vec<Node>,
}
struct Def {
    component: Component,
}
struct Components {
    defs: Vec<((String, u32), Def)>,
}
struct Lowerer<'a> {
    components: Components,
    class: Result<&'a [Attr], ()>,
}
impl Lowerer<'_> {
    fn class_rows(&self, _: &[Attr]) -> Result<Option<(String, Vec<Attr>)>, ()> {
        self.class.map(|rows| Some(("A".into(), rows.to_vec())))
    }
}
include!("absolute_body.rs");
