
// A poisoned Rust mutex still returns its guard. K decides whether the
// caller may use it. Refusal restores the original unwrap panic.
pub(super) fn access<T>(result:std::sync::LockResult<T>, drain:bool, extra:u64,
                        describe:impl FnOnce(&T)->(bool,usize)) -> (T,i32) {
    let (closed,count)=result.as_ref().map(describe).unwrap_or_default();
    let action=crate::k::ai_access(result.is_ok(),drain,closed,count as u64,extra).unwrap();
    let guard=match action {
        -1=>result.unwrap(),
        0|2|3|4=>result.unwrap_or_else(std::sync::PoisonError::into_inner),
        _=>unreachable!(),
    };
    (guard,action)
}
