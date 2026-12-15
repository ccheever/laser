/// Observe both direct and runtime calls.
pub fn parse_gesture_dsl(input: &str) -> Result<GestureDsl, GestureError> {
    let answer = unobserved_dsl(input);
    dsl_probe::emit(input, &answer);
    answer
}
mod dsl_probe {
    use super::*;
    use crate::gesture::program::*;
    use crate::property::Value;
    // ROWS
    pub(super) fn emit(s: &str, result: &Result<GestureDsl, GestureError>) {
        let mut b = u32::try_from(s.len()).unwrap().to_le_bytes().to_vec();
        b.extend(s.as_bytes());
        match result {
            Ok(dsl) => {
                b.push(0);
                let mut a = Vec::new();
                for clause in &dsl.clauses {
                    match clause {
                        GestureClause::Program(p) => {
                            let (r, d, h, c) = program_rows(p);
                            assert!(c.is_empty());
                            a.push(0.);
                            a.extend(r);
                            a.push(d.len() as f64);
                            a.push(h.len() as f64);
                            a.extend(d);
                            a.extend(h);
                        }
                        GestureClause::Recognizer { spec, scroll } => {
                            a.push(1.);
                            a.extend(spec_row(spec));
                            a.push(*scroll as u32 as f64);
                        }
                    }
                }
                b.extend(u32::try_from(a.len()).unwrap().to_le_bytes());
                for r in &dsl.relations {
                    let (k, x, y, end, gap) = match *r {
                        DslRelation::Simultaneous(x, y) => (0., x, y, 0., 0.),
                        DslRelation::Exclusive {
                            winner: x,
                            loser: y,
                        } => (1., x, y, 0., 0.),
                        DslRelation::Sequence {
                            first: x,
                            second: y,
                            mode: SequenceMode::OnFirstBegan,
                        } => (2., x, y, 0., 0.),
                        DslRelation::Sequence {
                            first: x,
                            second: y,
                            mode: SequenceMode::OnFirstEnded { max_gap_s: g },
                        } => (2., x, y, 1., g),
                        DslRelation::RequireFailure {
                            waiter: x,
                            dependency: y,
                        } => (3., x, y, 0., 0.),
                    };
                    a.extend([k, x as f64, y as f64, end, gap]);
                }
                for x in a {
                    b.extend(x.to_le_bytes());
                }
            }
            Err(e) => {
                let (tag, msg) = match e {
                    GestureError::InvalidSpec(m) => (1, *m),
                    GestureError::ConflictingRelation(m) => (2, *m),
                    GestureError::CyclicRelation => (3, ""),
                    GestureError::DepthExceeded => (4, ""),
                    GestureError::RecognizerLimitExceeded => (5, ""),
                    _ => panic!("{e:?}"),
                };
                b.push(tag);
                b.extend(msg.as_bytes());
            }
        }
        let mut line = u32::try_from(b.len()).unwrap().to_le_bytes().to_vec();
        line.extend(b);
        println!(
            "DSL {}",
            line.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    // CASES
    #[test]
    fn exercise() {
        for s in [
            "",
            " ",
            "tap;;pan",
            "Tap",
            "exclusive(0,1)",
            "tap()",
            "pan;",
            "tap () tail",
            "tap)",
            "unknown;pan(",
            "swipe(bad)",
            "swipe(right,foo)",
            "swipe(left,scroll=handoff)",
            "swipe(negative,knee=-1)",
            "swipe(positive,commit=1e999)",
            "swipe(either,commit=NaN)",
            "swipe(knee=nonsense)",
            "detents",
            "detents(height)",
            "detents(height,0,1,2)",
            "detents(0,1)",
            "detents(0,1,1)",
            "detents(0,1,2,scroll=simultaneous)",
            "height-drag(detents=1\u{2003}2 3, scroll=yield)",
            "height-drag(min=100,max=99)",
            "photo-transform",
            "photo-transform(min-scale=0)",
            "tap(taps=+6)",
            "tap(taps=256)",
            "tap(taps=0)",
            "tap(slop=4.,gap=.5,max-duration=+1)",
            "long-press(slop=4,duration=0)",
            "pan(x,pointers=1..16)",
            "pan(y,pointers=3)",
            "pan(horizontal,slop=3)",
            "pan(vertical)",
            "pan(x,y)",
            "pan(z)",
            "pan(pointers=x..2)",
            "pan(pointers=1..y)",
            "pan(pointers=1 ..2)",
            "pan(pointers=0)",
            "pan(pointers=256)",
            "pan(pointers=1..17)",
            "pinch",
            "rotate",
            "rotate(min-deg=-0)",
            "pinch(scroll=no)",
            "pinch(min-delta=inf)",
            "tap;pan;exclusive(0,0)",
            "tap;tap;exclusive(0,1);simultaneous(0,1)",
            "tap;tap;simultaneous(1,0);exclusive(0,1)",
            "tap;tap;exclusive(1,0);exclusive(0,1)",
            "tap;pan;sequence(0,1,gap=0)",
            "tap;pan;sequence(0,1,gap=.25)",
            "tap;pan;sequence(0,1,0)",
            "tap;pan;sequence(0,1,time=0)",
            "tap;pan;sequence(0)",
            "tap;exclusive(0)",
            "tap;simultaneous(-1,0)",
            "tap;exclusive(0,18446744073709551615)",
            "tap;exclusive(0,18446744073709551616)",
            "tap;tap;require-failure(1,0);sequence(1,0)",
            "tap;tap;tap;sequence(0,1);require-failure(2,1);sequence(2,0)",
            "tap;tap;tap;sequence(0,1);sequence(1,2);sequence(2,0)",
            "tap;pan;exclusive(0,1);exclusive(0,1)",
            "tap;tap;require-failure(+1,0)",
            " \u{00a0}tap\t, pan ( x , slop = +2 ), simultaneous(0,1) ",
            "tap(slop=-1);unknown",
            "tap(slop=-1);pan()(",
            "swipe(右)",
            "pan(slop=2,)",
        ] {
            let _ = parse_gesture_dsl(s);
        }
        for name in [
            "swipe",
            "detents",
            "height-drag",
            "photo-transform",
            "tap",
            "long-press",
            "pan",
            "pinch",
            "rotate",
        ] {
            for arg in ["oops=1", "bad", "scroll=bad", ""] {
                let _ = parse_gesture_dsl(&format!("{name}({arg})"));
            }
        }
        for n in [8, 9] {
            let mut s = "tap".to_string();
            for j in 0..n {
                s.push_str(&format!(";tap;sequence({j},{})", j + 1));
            }
            let _ = parse_gesture_dsl(&s);
        }
        for n in [255, 256, 257] {
            let _ = parse_gesture_dsl(&vec!["tap"; n].join(","));
        }
        let mut state = 0xa11ce_u64;
        for i in 0..160 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let axis = ["x", "y", "any"][i % 3];
            let policy = ["block", "yield", "simultaneous", "directional", "handoff"][i % 5];
            let _ = parse_gesture_dsl(&format!(
                "pan({axis},slop={},scroll={policy});tap(taps={});sequence(0,1,gap=0.3)",
                (state >> 24) as f64 / 9999999.,
                i % 9
            ));
        }
    }
}
