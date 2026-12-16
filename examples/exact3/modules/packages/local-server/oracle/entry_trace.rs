// Included only in the generated test binding. In particular a JNI wrapper
// can enter a C export, and concurrent callers can share a single handle.
std::thread_local! {
    static ENTRIES: std::cell::RefCell<Vec<(&'static str, Vec<String>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) struct Entry;

pub(crate) fn enter(name: &'static str) -> Entry {
    ENTRIES.with_borrow_mut(|entries| entries.push((name, Vec::new())));
    Entry
}

impl Drop for Entry {
    fn drop(&mut self) {
        let (name, calls) = ENTRIES.with_borrow_mut(|entries| entries.pop().unwrap());
        eprintln!("K_ENTRY {name} {}", calls.join(" "));
    }
}

fn completed(name: &str, operation: Option<u32>) {
    ENTRIES.with_borrow_mut(|entries| {
        for (_, calls) in entries {
            calls.push(match operation {
                Some(op) => format!("{name}:{op}"),
                None => name.to_owned(),
            });
        }
    });
}
