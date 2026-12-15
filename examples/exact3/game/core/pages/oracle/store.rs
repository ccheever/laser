// Some tests in the pages assignment use only store reexports.
use exact_game_core::{data, PagedDifference, PagedVec};
use exact_game_store::paged_text;
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn compare<T: data::Data + Copy + 'static>(a: &[T], b: &[T]) {
    let v: PagedVec<T> = a.iter().copied().collect();
    let w: PagedVec<T> = b.iter().copied().collect();
    let bytes = |s: &[T]| hex(&s.iter().flat_map(data::encode).collect::<Vec<_>>());
    println!(
        "diff {} {} {}",
        bytes(a),
        bytes(b),
        v.first_difference(&w).unwrap_or(u32::MAX)
    );
}
fn main() {
    compare(&[7u32], &[7, 8]);
    compare(&[7u32], &[6, 8]);
    compare(&[7u32], &[8]);
    compare(&[7u32], &[7]);
    let pair = [1.25f32, -2.5];
    compare(&pair, &pair[..1]);
    let a: PagedVec<f32> = pair.into_iter().collect();
    let b: PagedVec<f32> = [pair[0]].into_iter().collect();
    let found = PagedDifference::vector(&a, &b, vec![8]).unwrap();
    println!(
        "shown {} {}",
        hex(&data::encode(&pair[1])),
        hex(found.a.as_bytes())
    );
    println!("shown - {}", hex(found.b.as_bytes()));
    println!(
        "shown {} {}",
        hex(&data::encode(&pair)),
        hex(paged_text(Some(&pair)).as_bytes())
    );
    println!("shown - {}", hex(paged_text::<u32>(None).as_bytes()));
}
