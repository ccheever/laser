#[test]
fn ah_delta_low_level() {
    assert_eq!(wire_role(Role::None), Role::None as u8);
    assert_eq!(rgba_to_argb(0x12345678), 0x78123456);
    assert_eq!(rgba_to_argb(0), 0);
    assert!(!child_authored_inert(
        &Snapshot::default(),
        &BTreeSet::new(),
        9,
        true
    ));
    let mut b = vec![42];
    for v in ["", "a\0b", "🚆 \n台"] {
        let p = b.len();
        push_str(&mut b, v);
        assert_eq!(&b[p..p + 4], &(v.len() as u32).to_le_bytes());
        assert_eq!(&b[p + 4..], v.as_bytes());
    }
    let s = Snapshot::default();
    assert_eq!(scroll_extent(&s, &[3, 4], -3., 0.), (0., 0.));
}
#[test]
fn ah_delta_removal() {
    use exact_engine_api::{SafeAreaInsets, Viewport};
    let plan = contract::compile("component App\n  view\n    text \"hello\"\n")
        .unwrap()
        .encode();
    let mut st = Session::boot(
        &plan,
        1,
        Viewport {
            width: 350.,
            height: 670.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        crate::FixedMeasure,
    )
    .unwrap();
    let _ = st.take_and_acknowledge_delta().unwrap();
    let id = st.roots[0];
    for (table, mask) in loan::tables()
        .into_iter()
        .zip([1u8, 2, 2, 4, 4, 4, 4, 4, 4, 6, 8, 64, 128, 128, 132])
    {
        let mut rev = Revision::default();
        rev.removals.push(exact_scene::Removal {
            key: id as u64,
            table,
        });
        st.encode_delta(&rev, &[], false);
        let b = &st.delta_buf;
        assert_eq!(b[12], 0);
        assert_eq!(&b[25..29], &1u32.to_le_bytes());
        assert_eq!(&b[29..33], &id.to_le_bytes());
        assert_eq!(b[33], mask);
    }
}
