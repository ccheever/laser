use exact_markdown::*;

pub fn edited_records() -> Atoms {
    let mut a = Atoms::default();
    a.kinds.push(AtomKind {
        name: String::new(),
        role: AtomRole::Button,
        form: AtomForm::Scheme("UP:".into()),
    });
    a.kinds.push(AtomKind {
        name: "empty".into(),
        role: AtomRole::Link,
        form: AtomForm::Prefix(vec![]),
    });
    a.faces.insert(
        String::new(),
        AtomFace {
            direction: "custom".into(),
            aria_label: "accessible".into(),
            ..Default::default()
        },
    );
    a
}

#[test]
fn preserve_edited_records() {
    let a = edited_records();
    let mut expected = a.clone();
    expected.faces.get_mut("").unwrap().label = "accessible".into();
    assert_eq!(a.spoken(), expected);
    assert_eq!(a.face(""), a.faces.get(""));
    assert!(style_with("[x](up:1)", None, &a).atoms.is_empty());
}

#[test]
fn apply_order() {
    for ranges in [[(0, 2), (1, 3)], [(2, 2), (1, 1)], [(0, 4), (2, 4)]] {
        let edit = Edit {
            replacements: ranges
                .map(|(a, b)| (Range::new(a, b), String::new()))
                .into(),
            ..Default::default()
        };
        let panic = std::panic::catch_unwind(|| edit.apply("a🐚b")).unwrap_err();
        #[cfg(k_adapter)]
        assert_eq!(
            panic.downcast_ref::<String>().unwrap(),
            "md request 19 status 3"
        );
        drop(panic);
    }
    let edit = Edit {
        replacements: vec![
            (Range::new(3, 1), "x".into()),
            (Range::new(3, 4), "y".into()),
        ],
        ..Default::default()
    };
    assert_eq!(edit.apply("a🐚b"), "a🐚xy");
}

#[cfg(k_adapter)]
mod admission {
    include!("adapter/limits.rs");
    #[test]
    fn abi_boundaries() {
        use std::panic::catch_unwind;
        let max = u32::MAX as usize;
        assert_eq!(size(max), u32::MAX);
        for n in [max, max + 1, usize::MAX] {
            assert_eq!(segments("x", n), vec![Segment::Text("x")]);
            assert_eq!(segments_with_fences("x", n), vec![Segment::Text("x")]);
        }
        for i in 0..4 {
            let mut lengths = [2049, 0, 0, 0];
            lengths[i] = max + 1;
            assert!(catch_unwind(|| initial_words(10, lengths)).is_err());
            lengths[i] = max;
            assert_eq!(initial_words(3, lengths), 12288);
        }
        assert_eq!(initial_words(10, [max, 0, 0, 0]), 3);
        assert_eq!(initial_words(10, [2048, 0, 0, 0]), 12288);
        for n in [
            8_388_543, 8_388_544, 8_506_923, 9_000_000, 11_184_767, 11_184_768, 12_000_000,
        ] {
            assert_eq!(initial_words(3, [n, 0, 0, 0]), 12288);
        }
        assert_eq!(grow(8192, 0), 16384);
        assert_eq!(grow(8192, 1_100_000_000), 1_100_000_000);
        assert_eq!(grow(u32::MAX / 2 + 1, 0), u32::MAX);
    }
    use super::*;
}
