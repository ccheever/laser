// Time the whole components! parser and expander. The untracked look
// expansion is also a byte-for-byte golden in the original tests.
mod list;
mod pieces;
mod stock_list;
fn main() {
    let n=2048usize;
    let mut names:Vec<_>=(0..n).map(|i|format!("game::Look{i:04}")).collect();
    names.extend_from_within(0..n/2);
    let input:proc_macro2::TokenStream=format!("looks:[{}]", names.join(",")).parse().unwrap();
    let start=std::time::Instant::now();
    let stock=stock_list::expand(input.clone()).unwrap();
    let rust=start.elapsed().as_micros();
    let start=std::time::Instant::now();
    let actual=list::expand(input).unwrap();
    let integrated=start.elapsed().as_micros();
    let emitted=stock.to_string();
    assert_eq!(actual.to_string(),emitted);
    assert_eq!(emitted.matches("impl :: exact_game_core :: Look for").count(),n);
    println!("{} {} {} {} {}",names.len(),n,emitted.len(),rust,integrated);
}
