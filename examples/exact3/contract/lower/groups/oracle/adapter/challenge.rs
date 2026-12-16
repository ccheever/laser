// This switch is linked only into the isolated differential test build.
// Alter the value *after* a successful native call on this test thread.
thread_local! {
    static CHANGE:std::cell::Cell<Option<u32>>=const {std::cell::Cell::new(None)};
}
pub fn change_answer(op:Option<u32>){CHANGE.with(|c|c.set(op))}
fn challenged(op:u32,answer:u32)->u32 {
    if CHANGE.with(|c|c.get()==Some(op)){answer^1}else{answer}
}
