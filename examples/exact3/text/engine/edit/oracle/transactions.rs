use exact_layout::*;
use exact_text::edit::*;
use exact_text::lines::{BalancePolicy, Settings};
use exact_text_balance::search;

#[test]
fn transactions() {
    let mut shaper = DeterministicShaper { em: 1. };
    let width = LayoutUnit::from_raw(14 * 64);
    let bands = |_: LayoutUnit, _| vec![(LayoutUnit::ZERO, width)];
    for wrap in [TextStyle::default().text_wrap, TextWrap::Balance] {
        let mut p = ParagraphState::new(
            "one two three four five six seven eight nine ten ".repeat(3),
            TextStyle {
                text_wrap: wrap,
                ..Default::default()
            },
            Settings {
                width,
                ..Default::default()
            },
            Epoch(2),
            &mut shaper,
            None,
        )
        .unwrap();
        p.set_balance(
            BalancePolicy {
                select: search,
                max_lines: 20,
            },
            &mut shaper,
        )
        .unwrap();
        for (i, (a, b, insert, epoch, rev)) in [
            (99, 1, "", 2, None),
            (99, 1, "", 3, None),
            (0, 3, "🇦", 3, None),
            (1, 1, "x", 4, None),
            (0, 0, "a ", 4, Some(0)),
            (2, 2, "b ", 5, Some(0)),
            (2, 3, "c", 6, Some(1)),
            (4, 4, " ", 7, Some(u64::MAX)),
            (3, 4, "xy", 8, None),
        ]
        .into_iter()
        .enumerate()
        {
            let result = p.apply_in_environment(
                EditReceipt {
                    range: a..b,
                    new_text: insert.into(),
                    epoch: Epoch(epoch),
                },
                &mut shaper,
                rev.map(|_| &bands as &exact_text::lines::Exclusions<'_>),
                rev.map(EnvRevision),
            );
            println!(
                "EDIT {i} {result:?} {:?} {:?} {:?}",
                p.epoch(),
                p.text(),
                p.lines()
            );
        }
    }
}
