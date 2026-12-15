// Check the actual factory declaration sizes, then stress both sides of the
// ratio limit with those same spans. No test-only parser goes into production.
include!("ratchets.rs");
mod bridge {
    include!("bridge.rs");
}
mod chunks {
    include!(env!("BINDINGS"));
}
include!("decode.rs");

fn main() {
    let mut count = 0;
    for line in include_str!("vectors.tsv").lines() {
        let row = line.split('\t').collect::<Vec<_>>();
        if row[0] != "22" {
            continue;
        }
        let store = bytes(row[3]);
        let ends = nums(row[2]);
        let fields = ends
            .windows(2)
            .map(|p| &store[p[0] as usize..p[1] as usize])
            .collect::<Vec<_>>();
        let result = bridge::emit(22, &nums(row[1]), &fields);
        assert_eq!(result, bytes(row[4]));
        let Some((_, declaration)) = result.split_once('\n') else {
            continue;
        };
        let size = declaration.len();
        for nested in [true, false] {
            let spans = [FunctionSpan {
                nested,
                bytes: size,
            }];
            for length in [size, size * 100 / 225, size * 100 / 225 + 1] {
                assert_eq!(check_chunk_ratchets(length, &spans), linked(length, &spans));
                count += 1;
            }
        }
    }
    assert!(count > 0);
    println!("{count}");
}
