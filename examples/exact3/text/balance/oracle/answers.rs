// Run each public path once normally and once with a changed publication.
// The control builds still make the calls, then substitute the stock result.
use super::*;
use exact_text::lines::BalanceSearch;

pub fn check() {
    let g = &[3, 4];
    let width = LayoutUnit::from_raw(192);
    let measure = |i: usize, j: usize| (j - i) as f64;
    let expected = stock::select(5, g, width, 2, &mut |i, j| measure(i, j));
    assert_eq!(expected, [2, 4]);
    for entry in [
        "new",
        "try_new",
        "poll",
        "callback_poll",
        "search",
        "select",
    ] {
        let run = || {
            let mut credit = Budget::new(u32::MAX);
            let mut callback = |i, j, _: &mut Budget| Poll::Ready(measure(i, j));
            let answer = match entry {
                "select" => Poll::Ready(port::select(5, g, width, 2, &mut |i, j| measure(i, j))),
                "search" => port::search(5, g, width, 2).poll(&mut credit, &mut callback),
                "callback_poll" => BalanceSearch::poll(
                    &mut port::Balance::new(5, g, width, 2),
                    &mut credit,
                    &mut callback,
                ),
                "try_new" => port::Balance::try_new(5, g, width, 2)
                    .unwrap()
                    .poll(&mut credit, measure),
                "new" | "poll" => port::Balance::new(5, g, width, 2).poll(&mut credit, measure),
                _ => unreachable!(),
            };
            let Poll::Ready(ends) = answer else {
                panic!("did not publish")
            };
            if env!("STOCK_ENTRY") == entry {
                expected.clone()
            } else {
                ends
            }
        };
        assert_eq!(run(), expected);
        let (hook, changed) = match entry {
            "new" | "try_new" | "search" => ("balance_search", [3, 4]),
            _ => ("balance_step", [1, 4]),
        };
        laser_balance::inject(hook);
        assert_eq!(run(), changed, "ignored K answer for {entry}");
        laser_balance::inject("");
        println!("effect {entry} {hook}");
    }
    let n = 1usize << 32;
    laser_balance::inject("balance_wide");
    let changed = port::select(n, &[n - 1], width, 0, &mut |_, _| panic!());
    assert_eq!(changed, [n - 2]);
    laser_balance::inject("");
    println!("changed wide result observed");
}
