// Appended to a disposable copy so the test can set the private counter.
fn main() {
    for last in [
        (usize::MAX >> 3) - 1,
        usize::MAX >> 3,
        (usize::MAX >> 3) + 1,
        usize::MAX - 1,
        usize::MAX,
    ] {
        let table: &'static Mutex<Table<u32, u32>> = Box::leak(Box::new(Mutex::new(Table::new())));
        table.lock().unwrap().next = last;
        let result = std::panic::catch_unwind(|| Table::intern(table, 11, 42));
        let answer = match &result {
            Ok(item) => format!("id {}", item.id),
            Err(p) => p
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap().to_string()),
        };
        let guard = table.lock().unwrap_or_else(|e| e.into_inner());
        println!(
            "{last} {answer} {} {} {}",
            guard.next,
            table.is_poisoned(),
            guard.get(guard.next).is_some()
        );
    }
}
