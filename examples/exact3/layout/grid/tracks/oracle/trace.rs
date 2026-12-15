fn record(line: String) {
    use std::{collections::BTreeSet, sync::Mutex};
    static SEEN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    if SEEN.lock().unwrap().insert(line.clone()) {
        println!("GD|{line}|");
    }
}
