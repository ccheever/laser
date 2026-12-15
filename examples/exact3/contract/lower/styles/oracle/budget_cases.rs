use super::{emit, Span};
include!("budget.rs");
mod expr { include!("fold_cases.rs"); }
mod math { include!("math_cases.rs"); }

fn kind(limit: Limit) -> u64 {
    match limit {
        Limit::Visits => 1,
        Limit::Depth => 2,
        Limit::Bytes => 3,
    }
}

pub fn run() {
    math::run();
    expr::run();
    for limit in [Limit::Visits, Limit::Depth, Limit::Bytes] {
        for (line, col) in [(0, 0), (1, 23), (42, 4), (u32::MAX, u32::MAX)] {
            let at = Span::point(line, col);
            let mut input = line.to_le_bytes().to_vec();
            input.extend(col.to_le_bytes());
            let message = limit.diagnostic(at);
            emit("budget_message", "", &input, kind(limit), message.as_bytes());
        }
    }
    emit("budget_new", "", &[], Budget::new().steps as u64, &[]);
    for steps in [0, 1, 15, 16, 512, 4095, 4096] {
        for n in [
            0, 1, steps, steps + 1, 4095, 4096, 4097, MAX_STRING - 1, MAX_STRING,
            MAX_STRING + 1, u32::MAX as usize + 1, usize::MAX,
        ] {
            for op in 0..3u8 {
                let mut budget = Budget::new();
                budget.visit(FOLD_STEPS - steps).unwrap();
                let ok = match op {
                    0 => budget.visit(n),
                    1 => budget.check_string::<false>(n),
                    _ => budget.check_string::<true>(n),
                };
                assert_eq!(ok.is_some(), budget.exhausted.is_none());
                let mut input = vec![op];
                input.extend((steps as u32).to_le_bytes());
                input.extend((n as u64).to_le_bytes());
                let code = budget.exhausted.map_or(0, kind) << 32 | budget.steps as u64;
                emit("budget", "", &input, code, &[]);
            }
        }
    }
}
