include!("fixture.rs");

fn widths(space: i32, minima: &[i32], factors: &[f32]) -> Vec<i32> {
    let result = reference(space, minima, factors);
    println!(
        "{space}\t{minima:?}\t{:?}\t{result:?}",
        factors.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
    result
}

fn main() {
    fractional_tracks_keep_the_carry_in_track_order();
    a_frozen_minimum_spends_at_equality_and_keeps_the_carry_below_it();
}
