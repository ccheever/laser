use super::{ca,Doc};
use contract_syntax::{Stmt,Binding};

pub fn diagnostics(op:u32,d:&Doc,_:&contract_types::Checked<'_>)->Vec<ca::AnalyzeError>{
    ca::test_pass(op,&d.data,&d.spans)
}
pub fn later(d:&Doc,_:&[Stmt],_:&[&str],_:&[Binding])->bool {
    ca::test_later(&d.data)
}
