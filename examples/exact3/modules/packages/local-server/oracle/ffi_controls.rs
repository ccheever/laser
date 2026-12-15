// Exercise the same poison recovery as the exports without unwinding
// through a foreign C boundary when the binding gives a wrong command.
#[test]
fn recovers_poisoned_session() {
    let lock = Mutex::new(37);
    let poisoned = Err(std::sync::PoisonError::new(lock.lock().unwrap()));
    assert_eq!(*guard(-3, poisoned), 37);
}
