thread_local!{
    static REPLIES:std::cell::RefCell<Vec<(String,Option<String>)>>=const {std::cell::RefCell::new(Vec::new())};
}
fn colour_literal(v:&str)->Option<String>{
    let reply=crate::import::colour_literal(v);
    REPLIES.with_borrow_mut(|q|q.push((v.to_owned(),reply.clone())));
    reply
}
pub(crate) fn sample(ty:&str,v:&Value)->(Option<Result<String,String>>,Vec<(String,Option<String>)>){
    let answer=if ty=="color"{colour(v).map(Ok)}else{Some(text(ty,v))};
    (answer,REPLIES.with_borrow_mut(std::mem::take))
}

pub(crate) fn take_replies()->Vec<(String,Option<String>)>{
    REPLIES.with_borrow_mut(std::mem::take)
}
