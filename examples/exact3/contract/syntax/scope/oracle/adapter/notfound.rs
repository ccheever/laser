use crate::{File,Node,RoutesDecl};
/// Query the implicit fallback.
pub fn implicit_notfound(file:&File)->bool{crate::sc_bridge::implicit(file)}
pub(crate) fn implicit_notfound_view(routes:&RoutesDecl,view:&[Node])->Option<Vec<Node>>{
    crate::sc_bridge::screens(routes,view)
}
