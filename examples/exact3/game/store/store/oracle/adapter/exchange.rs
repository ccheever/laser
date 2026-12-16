// A scalar-only bridge for the Miri interpreter. All memory accesses stay
// under strict provenance. Publish complete messages via atomic rename.
use std::fs;
use std::path::Path;

fn call(name: &str, args: &[u64]) -> u64 {
    let root = Path::new(env!("STORE_EXCHANGE"));
    let mut request = name.to_owned();
    for arg in args {
        request.push(' ');
        request.push_str(&arg.to_string());
    }
    fs::write(root.join("writing"), request).unwrap();
    fs::rename(root.join("writing"), root.join("request")).unwrap();
    let response = root.join("response");
    for _ in 0..10000 {
        if let Ok(message) = fs::read_to_string(&response) {
            fs::remove_file(&response).unwrap();
            return message.parse().unwrap();
        }
        std::thread::yield_now();
    }
    panic!("K did not answer {name}");
}

pub fn gs_lend_read(index: u32, generation: u32, held: u32, current: u32, alive: bool,
                    present: bool, iterating: bool, injected: bool) -> Option<u32> {
    Some(call("gs_lend_read", &[index as u64, generation as u64, held as u64,
        current as u64, alive as u64, present as u64, iterating as u64, injected as u64]) as u32)
}

pub fn gs_allocator_matches(g: u32, expected: u32, live: bool) -> Option<bool> {
    Some(call("gs_allocator_matches", &[g as u64, expected as u64, live as u64]) != 0)
}

pub fn gs_advance(revision: u64) -> Option<u64> {
    let next = call("gs_advance", &[revision]);
    (next != 0).then_some(next)
}

pub fn gs_column_prepare(hot: u32, page: u32, every: bool) -> Option<bool> {
    Some(call("gs_column_prepare", &[hot as u64, page as u64, every as u64]) != 0)
}
