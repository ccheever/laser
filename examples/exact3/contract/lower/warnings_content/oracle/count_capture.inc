// Capture the replies of the original visitor's calls to contract-types.
// Keys identify live expressions only during one call. No address is serialized.
use contract_types::{Scope,Shapes,Ty,TypeError};
use std::collections::HashMap;
thread_local! {
    static ANSWERS: std::cell::RefCell<HashMap<*const Expr,u8>>=Default::default();
}
pub(in crate::warnings) fn observe(e:&Expr,s:&Scope,shapes:&Shapes)->Result<Ty,TypeError>{
    let result=contract_types::infer(e,s,shapes);
    ANSWERS.with(|a|a.borrow_mut().insert(e,if matches!(result,Ok(Ty::Number)){1}else{2}));
    result
}
impl Tree{
    pub fn counts(c:&Checked<'_>)->Tree{
        let Projection{mut tree,loans,..}=Projection::<true>::new(c);
        let mut p=0;
        let replies=ANSWERS.with(|a|a.take());
        for index in 0..tree.sites.len(){
            let loan=u32::from_le_bytes(tree.data[p+8..p+12].try_into().unwrap()) as usize;
            let span=tree.sites[index];
            let next=u32::try_from(tree.coordinates.len()).unwrap();
            let code=*tree.coordinates.entry(span).or_insert(next);
            tree.data[p+8..p+12].copy_from_slice(&code.to_le_bytes());
            if tree.data[p+20]==54{
                let Input::Expr(x)=loans[loan] else{unreachable!()};
                tree.data[p+37]=replies.get(&(x as *const Expr)).copied().unwrap_or(0);
            }
            p+=21+u32::from_le_bytes(tree.data[p+12..p+16].try_into().unwrap()) as usize;
        }
        assert_eq!(p,tree.data.len());
        tree
    }
}
