use exact_layout::LayoutUnit;
use exact_text_balance::select;
#[test]
fn skipped_full_width() {
    for n in [1usize << 32, (1usize << 32) + 1] {
        let ends = [n - 1];
        assert_eq!(
            select(n, &ends, LayoutUnit::ZERO, 0, &mut |_, _| panic!(
                "skipped search measured"
            )),
            ends
        );
    }
}
