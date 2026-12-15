include!("fixture.rs");

fn widths(space: i32, minima: &[i32], factors: &[f32]) -> Vec<i32> {
    std::hint::black_box(reference(space, minima, factors))
}

fn main() {
    let start = std::time::Instant::now();
    for _ in 0..250 {
        fractional_tracks_keep_the_carry_in_track_order();
        a_frozen_minimum_spends_at_equality_and_keeps_the_carry_below_it();
    }
    println!("{}", start.elapsed().as_nanos());
}
