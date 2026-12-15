// Include the production item verbatim so this slice also works during a cold Cargo build.
include!("split_item.rs");

fn main() {
    for line in std::io::stdin().lines() {
        let s = line.unwrap();
        for fallback in [false, true] {
            let spans: Vec<_> = split_parts(&s, fallback)
                .into_iter()
                .map(|part| [part.as_ptr() as usize - s.as_ptr() as usize, part.len()])
                .collect();
            println!("{spans:?}");
        }
    }
}
