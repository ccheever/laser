mod bridge {
    include!("bridge.rs");
    include!("style.rs");
}
include!("decode.rs");

fn main() {
    // Exercise the checked-length fallback using the binding group's
    // unmodified Rust classifications and our own Rust printer answers.
    let lines: Vec<_> = include_str!("vectors.tsv")
        .lines()
        .filter(|line| line.starts_with("20\t1,2,"))
        .collect();
    assert!(!lines.is_empty());
    let mut count = 0;
    let mut fallback = 0;
    for row in include_str!("style.tsv").lines() {
        let (id, expected) = row.split_once('\t').unwrap();
        let numeric = bridge::numeric(id.parse().unwrap());
        assert_eq!(numeric, expected == "1");
        for line in &lines {
            let parts: Vec<_> = line.split('\t').collect();
            let store = bytes(parts[3]);
            let ends = nums(parts[2]);
            let fields = ends
                .windows(2)
                .map(|p| &store[p[0] as usize..p[1] as usize])
                .collect::<Vec<_>>();
            let mut args = nums(parts[1]);
            args[2] = numeric as u32;
            let actual = bridge::emit(20, &args, &fields);
            if numeric {
                assert!(actual.is_empty());
                fallback += 1;
            } else {
                assert_eq!(actual, bytes(parts[4]));
            }
            count += 1;
        }
    }
    assert!(fallback > 0 && fallback < count);
    println!("{count}");
}
