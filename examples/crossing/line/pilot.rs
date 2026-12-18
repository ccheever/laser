//! @ref LLP 0049.019#before-dispatch — evaluate the portable submission
//! directly. Use a logical list, never its private physical format.
use laser_pilot::{ExecOutcome, PilotState, Val};

fn u(n: u32) -> Val {
    Val::Int(n.into())
}

fn main() {
    let file = std::env::args().nth(1).unwrap();
    let path = std::path::Path::new(&file);
    let (graph, _) = laser_ir::load_k_selection(path).unwrap();
    assert!(graph.diagnostics.is_empty(), "{:?}", graph.diagnostics);
    assert!(graph.modules.iter().all(|m| !m.has_errors()));
    let name = path.file_stem().unwrap().to_str().unwrap();
    let ir = graph.modules.iter().find(|m| m.name == name).unwrap();
    let run = |name: &str, args: &mut [Val], want: u64| {
        let got = PilotState::new_program(ir, &graph.modules, 1_000_000).eval_fn(name, args);
        assert_eq!(
            got,
            ExecOutcome::Return(Val::Int(want.into())),
            "{name} on {args:?}"
        );
    };
    let alphabet = [0, 1, 2, u32::MAX - 1, u32::MAX];
    let mut fits = 0;
    let mut hits = 0;
    for a in alphabet {
        for b in alphabet {
            for c in alphabet {
                for cap in 0..=5 {
                    let mut physical = Val::Slice(vec![u(314159); cap]);
                    let mut logical = Vec::<u32>::new();
                    for (data, rollback, width) in [
                        (&[a, b, c][..], 0, u32::MAX),
                        (&[c, b][..], 1, b),
                        (&[0, a, c][..], 2, u32::MAX),
                        (&[][..], 0, 0),
                        (&[b, 0, c][..], 3, a),
                    ] {
                        logical.truncate(logical.len().saturating_sub(rollback));
                        let old = logical.len();
                        let mut sum = logical.iter().sum::<u32>();
                        for &x in data {
                            if logical.len() == cap {
                                break;
                            }
                            let Some(next) = sum.checked_add(x) else {
                                break;
                            };
                            if next > width {
                                break;
                            }
                            logical.push(x);
                            sum = next;
                        }
                        let new = logical.len();
                        let input = Val::Slice(data.iter().copied().map(u).collect());
                        let mut call = [input.clone(), physical.clone(), u(old as u32), u(width)];
                        run("fit", &mut call, ((new as u64) << 32) | u64::from(sum));
                        fits += 1;
                        assert_eq!(call[0], input);
                        let [_, result, _, _] = call;
                        let (Val::Slice(before), Val::Slice(after)) = (&physical, &result) else {
                            panic!()
                        };
                        assert_eq!(before[..old], after[..old]);
                        assert_eq!(before[new..], after[new..]);
                        physical = result;
                        for x in alphabet {
                            let mut remaining = x;
                            let mut expected = 0;
                            for &advance in &logical {
                                let Some(rest) = remaining.checked_sub(advance) else {
                                    break;
                                };
                                remaining = rest;
                                expected += 1;
                            }
                            let mut read = [physical.clone(), u(new as u32), u(x)];
                            run("hit", &mut read, expected);
                            hits += 1;
                            assert_eq!(read[0], physical);
                        }
                    }
                    let mut invalid = [Val::Slice(vec![]), physical.clone(), u(u32::MAX), u(0)];
                    run("fit", &mut invalid, u64::MAX);
                    assert_eq!(invalid[1], physical);
                    run(
                        "hit",
                        &mut [physical, u(u32::MAX), u(0)],
                        u64::from(u32::MAX),
                    );
                    fits += 1;
                    hits += 1;
                }
            }
        }
    }
    println!("Pilot passed {fits} fits and {hits} hits");
}
