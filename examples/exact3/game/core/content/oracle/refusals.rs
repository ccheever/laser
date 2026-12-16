// Functions appended in the scratch workspace come from the pinned source.
use exact_game_core::data::refusal::Fragment;
pub fn stock(code: u32, name: &'static str, a: u64, b: u64) -> Fragment {
    match code {
        121 => content_limit(),
        490 => source_required(17, name),
        491 => start_required(17, name),
        492 => missing(17, name, a),
        493 => decode(17, name, a),
        494 => canonical(17, name, a, b),
        495 => computed(17, name),
        496 => not_content(17, name),
        497 => wrong_args(17, name),
        498 => insertion(name),
        499 => collision(a),
        _ => unreachable!(),
    }
}

pub fn project(code: u32, name: &'static str, f: &Fragment) -> (&'static str, Vec<u8>, Vec<u64>) {
    use exact_game_core::data::refusal::Argument;
    let mut wire = vec![];
    f.data
        .write(|part| {
            wire.extend_from_slice(part);
            Ok::<(), ()>(())
        })
        .unwrap();
    assert_eq!(wire.remove(0), 0);
    let mut pairs = vec![];
    let mut argument = name;
    for arg in &f.data.arguments {
        match arg {
            Argument::Unsigned(bits) => pairs.extend([1, *bits]),
            Argument::Text(s) => {
                if code == 121 {
                    argument = s;
                } else {
                    assert_eq!(*s, name);
                }
                pairs.extend([3, 0]);
            }
            _ => panic!("unexpected content argument {arg:?}"),
        }
    }
    (argument, wire, pairs)
}
