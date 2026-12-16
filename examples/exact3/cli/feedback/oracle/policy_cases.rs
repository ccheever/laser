mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
use bridge::library as k;
use serde_json::json;
use std::env;
#[derive(Clone, Copy, PartialEq)]
enum ConsentMode {
    Ask,
    Local,
    Always,
    Never,
}
struct Consent {
    mode: ConsentMode,
    include_surface: bool,
}
fn malformed(message: &str) -> (bool, Option<String>) {
    (false, Some(message.to_owned()))
}
include!("stage_gate.rs");
include!("policy_impl.rs");

fn main() {
    let times = env::args().nth(1);
    let values = ["", "1", "true", " TrUe\u{3000}", "0", "yes", "11"];
    let mut rows = Vec::new();
    for (m, mode) in [
        ConsentMode::Ask,
        ConsentMode::Local,
        ConsentMode::Always,
        ConsentMode::Never,
    ]
    .into_iter()
    .enumerate()
    {
        for value in values {
            env::set_var("EXACT3_FEEDBACK_AUTO_SEND", value);
            let mut answers = vec![];
            for bits in 0..16u32 {
                for tier in 0..4 {
                    for (hits, matches) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let a = Consent {
                            mode,
                            include_surface: bits & 8 != 0,
                        };
                        let expected = original(
                            a,
                            (bits & 1 != 0).then_some(()),
                            bits & 2 != 0,
                            bits & 4 != 0,
                            tier,
                            matches,
                            hits,
                        );
                        let actual = policy(
                            &mode,
                            value,
                            bits & 1 != 0,
                            bits & 2 != 0,
                            bits & 4 != 0,
                            bits & 8 != 0,
                            tier,
                            matches,
                            hits,
                        );
                        assert_eq!(expected, actual);
                        answers.push(expected)
                    }
                }
            }
            rows.push(json!([m, value, answers]))
        }
    }
    if let Some(v) = times {
        let mut n = 0;
        let start = std::time::Instant::now();
        for _ in 0..40 {
            for mode in [ConsentMode::Ask, ConsentMode::Always] {
                for bits in 0..32 {
                    for tier in 1..=2 {
                        let (prompt, reason) = if v == "k" {
                            let auto = env::var("EXACT3_FEEDBACK_AUTO_SEND").unwrap_or_default();
                            policy(
                                &mode,
                                &auto,
                                bits & 1 != 0,
                                bits & 2 != 0,
                                bits & 4 != 0,
                                bits & 8 != 0,
                                tier,
                                bits >> 4,
                                0,
                            )
                        } else {
                            original(
                                Consent {
                                    mode,
                                    include_surface: bits & 8 != 0,
                                },
                                (bits & 1 != 0).then_some(()),
                                bits & 2 != 0,
                                bits & 4 != 0,
                                tier,
                                bits >> 4,
                                0,
                            )
                        };
                        n += usize::from(prompt) + reason.map_or(0, |s| s.len());
                    }
                }
            }
        }
        println!("{} {n}", start.elapsed().as_nanos());
        return;
    }
    for row in rows {
        println!("{row}")
    }
}
