#[path = "../answers.rs"]
mod answers;
#[path = "../adapter/lib.rs"]
mod port;
use exact_layout::{Budget, LayoutUnit};
use exact_text_balance as stock;
use laser_balance::take_calls;
use std::task::Poll;

fn main() {
    let width = LayoutUnit::from_raw(192);
    let g = &[3, 4];
    let measure = |i: usize, j: usize| (j - i) as f64;
    let expected = stock::select(5, g, width, 2, &mut |i, j| measure(i, j));
    let actual = if std::env::args().nth(1).is_some() {
        stock::select(5, g, width, 2, &mut |i, j| measure(i, j))
    } else {
        port::select(5, g, width, 2, &mut |i, j| measure(i, j))
    };
    assert_eq!(expected, actual);
    let trace = take_calls();
    assert!(
        trace.len() == 12
            && trace.starts_with(&["balance_search", "balance_search", "balance_step"]),
        "adapter skipped K"
    );
    assert!(trace[2..].iter().all(|&name| name == "balance_step"));
    let mut job = port::search(5, g, width, 2);
    let mut budget = Budget::new(u32::MAX);
    let result = job.poll(&mut budget, &mut |i, j, _| Poll::Ready(measure(i, j)));
    assert_eq!(result, Poll::Ready(expected));
    assert_eq!(trace, take_calls());
    let n = 1usize << 32;
    assert_eq!(
        port::select(n, &[n - 1], width, 0, &mut |_, _| panic!()),
        [n - 1]
    );
    assert_eq!(take_calls(), ["balance_wide"]);
    println!(
        "{} calls each for select and callback search, 1 wide skip",
        trace.len()
    );
    answers::check();
}
