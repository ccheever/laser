use contract_syntax::ast;
mod binds;
include!("adapter/bounds.rs");
mod corpus;
mod locations;
mod probe;
mod vectors;

fn main() {
    match std::env::args().nth(1).unwrap().as_str() {
        "vectors" => vectors::main(),
        "locations" => locations::main(),
        "binds" => binds::main(),
        "probe" => {
            let max = usize::try_from(u32::MAX).unwrap();
            let cases = [
                (0, 0, Some((0, 0))),
                (max - 1, 1, Some((u32::MAX - 1, u32::MAX))),
                (max, 0, Some((u32::MAX, u32::MAX))),
                (max, 1, None),
                (max + 1, 0, None),
                (usize::MAX, 1, None),
            ];
            for (start, count, wanted) in cases {
                assert_eq!(wire_bounds(start, count), wanted);
                if let Some(pair) = wanted {
                    assert_eq!(wire_append(start, count), pair);
                }
            }
            eprintln!("checked endpoints {}", cases.len());
            probe::main()
        }
        "corpus" => corpus::main(),
        _ => panic!("unknown oracle"),
    }
}
