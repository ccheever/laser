// The same source is also linked as contract_difftest::rng by the Cargo oracle.
use rng::Rng;

fn main() {
    // All default seed ranges in tests/gen.rs and src/gen/tests.rs, plus
    // the out-of-range deterministic case and arithmetic edges.
    for seed in (0..2000).chain([12345, u64::MAX, 1 << 63, 0x61c8864680b583eb]) {
        let mut r = Rng::new(seed);
        let x = r.next_u64();
        let zero = r.below(0);
        let high = r.below(u64::MAX - seed);
        let chance = r.chance(seed % 4, 3) as u64;
        let pick = r.pick(&[0, 1, 2, 3, 4]);
        let range = r.range(7, 9);
        let weighted = r.weighted(&[0, 1, 0, 3]);
        let fallback = r.weighted(&[0, 0]);
        let last = r.next_u64();
        println!("{seed} {x} {zero} {high} {chance} {pick} {range} {weighted} {fallback} {last}");
    }
}
