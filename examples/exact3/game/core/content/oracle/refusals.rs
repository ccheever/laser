// Functions appended in the scratch workspace come from the pinned source.
use exact_game_core::data::refusal::Fragment;
pub fn sample(code: u32, name: &'static str, a: u64, b: u64) -> String {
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
    .to_string()
}
