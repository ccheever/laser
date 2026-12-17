//! @ref LLP 0049.002#revision — the statement must depend on the
//! actual program and entry, even with identical arithmetic words.
use super::*;

const PAIR: &str = include_str!("../../../../../examples/crossing/paired.lsrk");
const FULL: &str = include_str!("../../../../../examples/crossing/splits/pair.lsrm");

#[test]
fn value_input_tracks_both_sides_and_rejects_unsupported_effects() {
    let m = checked(PAIR);
    let graph = good(&m, FULL);
    let unit = graph.value_input().unwrap();
    let image = format!("words := {:?}", graph.call_image().unwrap());
    assert!(unit.contains(&image) && unit.contains("K.call (K.xor64"));
    assert!(!unit.contains("xor_step"));
    let changed = checked(&PAIR.replace("return a^word", "return word-%a"));
    let other = good(&changed, FULL).value_input().unwrap();
    assert!(other.contains(&image) && other.contains("K.call (K.minus (K.var 1) (K.var 0)"));
    assert_ne!(other, unit);
    let unsupported = checked(&PAIR.replace("a^word", "a*%word"));
    assert!(good(&unsupported, FULL).value_input().is_err());
    let seed = good(&m, &FULL.replace("#3", "#4")).value_input().unwrap();
    assert!(!seed.contains(&image));
    for i in [0, 1] {
        let mut g = good(&m, FULL);
        if i == 0 {
            g.bindings.swap(0, 1);
            g.bindings[0].0 = 0;
            g.bindings[1].0 = 1;
        } else {
            g.outputs[0].0 = 9;
        }
        let edit = g.value_input().unwrap();
        assert!(edit.contains(&image));
        assert_ne!(edit, unit);
    }
}

#[test]
fn only_distinct_ordinary_registers_at_entry() {
    let m = checked(PAIR);
    for r in [0, 16, 17, 30] {
        let invalid = FULL.replace("bind x1", &format!("bind x{r}"));
        assert!(Region::parse(&m, &invalid).is_err());
        let mut g = good(&m, FULL);
        g.bindings[1].0 = r;
        assert!(g.value_input().is_err());
        if r > 0 {
            let mut g = good(&m, FULL);
            g.outputs[0].0 = r;
            assert!(g.value_input().is_err());
        }
    }
}
