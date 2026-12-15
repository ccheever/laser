
// This scratch-only recorder observes calls at the graph owner boundary.
// Retains made by the transaction snapshot have their own lifetime test.
std::thread_local! {
    static ACTIONS:std::cell::RefCell<Option<Vec<u64>>>=Default::default();
}
pub(crate) fn begin_actions() {
    ACTIONS.with(|v|*v.borrow_mut()=Some(Vec::new()));
}
pub(crate) fn end_actions()->Vec<u64> {
    ACTIONS.with(|v|v.borrow_mut().take().unwrap())
}
fn observe_action(op:u64,id:u32) {
    ACTIONS.with(|v|if let Some(a)=v.borrow_mut().as_mut(){a.push((op<<32)|u64::from(id))});
}
