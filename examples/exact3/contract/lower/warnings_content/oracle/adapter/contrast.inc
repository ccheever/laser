use contract_syntax::Expr;
use super::wc::{self,Tree};
pub(super) fn split_light_dark(raw:&str)->Option<(&str,&str)>{
    let mut offsets=[0;4];
    wc::api::cl_warnings_split_light_dark(raw.as_bytes(),&mut offsets).unwrap()
        .then(||(&raw[offsets[0] as usize..offsets[1] as usize],&raw[offsets[2] as usize..offsets[3] as usize]))
}
pub(super) fn same_light_dark(raw:&str)->bool{
    wc::api::cl_warnings_same_light_dark(raw.as_bytes()).unwrap()
}
pub(super) fn dark_accent_fill(e:&Expr)->bool{
    let mut tree=Tree::new();
    tree.expr(e);
    tree.end();
    wc::api::cl_warnings_dark_accent_fill(&tree.data).unwrap()
}
