use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq)]
enum ExternalKind { Func, Memory }
fn main() {
    for photo in [false, true] {
        // Original required-export declaration.
        let all = required.clone();
        let names: Vec<_> = all.keys().copied().collect();
        for mask in 0..(1 << names.len()) {
            required = all.clone();
            for (i, name) in names.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    required.remove(name);
                }
            }
            let want = required.first_key_value().map(|(k, _)| *k).unwrap_or("-");
            println!("{} {mask} {want}", photo as u32);
        }
    }
}
