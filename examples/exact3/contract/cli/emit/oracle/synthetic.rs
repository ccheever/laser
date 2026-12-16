// Test-only bridge for the exact generic callback fixtures in live.rs.
// The production provider in symbols lends the raw Ty discriminants.
use crate::typescript::{Loan, Table};
pub(crate) enum Node<'a, Id> {
    Number,
    Bool,
    String(Vec<&'a str>),
    Unit,
    Option(Id),
    List(Id),
    Record(&'a str, Vec<(&'a str, Id)>),
}
pub(crate) trait Synthetic {
    type Id: Clone;
    fn node<'a>(&'a self, ty: &'a Self::Id) -> Option<Node<'a, Self::Id>>;
}
impl<T: Synthetic> Table for T {
    type Id = T::Id;
    fn lend(&self, ty: &T::Id, out: &mut Loan<T::Id>) {
        match self.node(ty) {
            None => out.atom(13),
            Some(Node::Number) => out.atom(0),
            Some(Node::Bool) => out.atom(1),
            Some(Node::Unit) => out.atom(3),
            Some(Node::Option(id)) => {
                out.atom(4);
                out.child(id);
            }
            Some(Node::List(id)) => {
                out.atom(5);
                out.child(id);
            }
            Some(Node::String(values)) => {
                out.row(9, None, None, values.len());
                for s in values {
                    out.label(s);
                }
            }
            Some(Node::Record(name, fields)) => {
                out.row(6, Some(name), None, fields.len());
                for (key, id) in fields {
                    out.label(key);
                    out.child(id);
                }
            }
        }
    }
}
