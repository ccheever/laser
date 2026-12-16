#[test]
fn ah_delta_retained() {
    let mut inert = Rows::default();
    assert!(inert.is_empty());
    assert!(inert.insert(1));
    assert!(!inert.insert(1));
    assert!(inert.contains(&1));
    assert!(inert.remove(&1));
    assert!(!inert.remove(&1));
    assert!(inert.is_empty());
    let mut g = Generations::default();
    g.insert(u32::MAX, 34);
    g.insert(0, 0);
    assert_eq!(g.get(&0), Some(&0));
    assert_eq!(g.get(&u32::MAX), Some(&34));
    g.clear();
    assert_eq!(g.get(&0), None);
    assert!(g.is_empty());
    let mut values = Rows::default();
    assert!(values.put(5, &[]));
    assert_eq!(values.get(&5), Some(&[][..]));
    assert!(values.put(4, &[0x80000000, 0x7f800000]));
    assert!(!values.put(4, &[0x80000000, 0x7f800000]));
    assert!(values.put(4, &[0, 0x7f800000]));
    assert!(values.put(5, &[4, 8, 2, 4]));
    assert_eq!(values.get(&5), Some(&[4, 8, 2, 4][..]));
    let mut names = Labels::default();
    names.put(42, "a\0b");
    names.put(2, "");
    names.put(3, "root");
    names.put(3, "選択");
    assert_eq!(names.get(&42), Some("a\0b"));
    assert_eq!(names.get(&2), Some(""));
    assert_eq!(names.get(&3), Some("選択"));
    assert_eq!(names.get(&55), None);
    assert_eq!(names.iter().count(), 3);
}
#[test]
fn ah_delta_move_loan() {
    assert!(k::ah_delta_track_moves(true, false, true).unwrap());
    assert!(!k::ah_delta_track_moves(false, true, true).unwrap());
    assert!(k::ah_delta_quiet(false, false, true).unwrap());
    assert!(!k::ah_delta_quiet(false, false, false).unwrap());
    let mut rev = Revision::default();
    rev.header.roots = 3;
    rev.children = vec![1, 21, 3, 5];
    assert_eq!(root_prefix(&rev), [1, 21, 3]);
    let rows = [32, 1, 4, 1, 4, 8, 1, 0, 1, 0, 3, 1, 7, 1, 6];
    let mut dst = [0; 3];
    assert_eq!(
        k::ah_delta_moves(&[1, 8], &rows, &mut [0; 2], &mut dst).unwrap(),
        1
    );
    assert_eq!(dst[0], 32);
}

#[test]
fn ah_delta_merge() {
    let a: Rows = [9, 2, 3, 7, 9].into_iter().collect();
    let b: Rows = [0, 3, 4, 7, 8, u32::MAX].into_iter().collect();
    assert_eq!(a.scan(&b, true), [0, 2, 4, 8, 9, u32::MAX]);
    assert_eq!(a.scan(&b, false), [0, 2, 3, 4, 7, 8, 9, u32::MAX]);
    assert_eq!(a.keys(), [2, 3, 7, 9]);
}

#[test]
fn ah_delta_walk_and_events() {
    let mut dst = [1u32; 13];
    assert!(k::ah_delta_channels(&[], true, &mut dst).unwrap());
    assert_eq!(dst, [0; 13]);
    assert_eq!(
        k::ah_delta_ink(&[5, 5, 2, 0, 1, 7, 0, 0, 0, 0]).unwrap(),
        0x307000000
    );
    assert!(k::ah_delta_scheme(128).unwrap());
    assert!(k::ah_delta_symbol_fallback(true, false).unwrap());
    assert!(k::ah_delta_image(2).unwrap());
    assert_eq!(
        k::ah_delta_entry_flags(2, false, true, true, true).unwrap(),
        6
    );
    assert_eq!(k::ah_delta_sections(255, true, true, &mut dst).unwrap(), 10);
    assert_eq!(&dst[..10], &[11, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
    let mut walk = Walk::default();
    assert!(walk.pop().is_none());
    walk.push(0, true);
    walk.push(u32::MAX, false);
    assert_eq!(walk.pop(), Some((u32::MAX, false)));
    assert_eq!(walk.pop(), Some((0, true)));
    assert!(walk.pop().is_none());
    let mut marks = [0; 2];
    let entries = [7, 0, 0, 1, 0, 7, 1, 255, 1, 30];
    assert!(
        k::ah_delta_gesture_plan(false, &entries, &mut [0; 2], &mut [0; 2], &mut marks).unwrap()
    );
    assert_eq!(marks, [1, 0]);
    assert_eq!(k::ah_delta_retire(true).unwrap(), 1);
    assert_eq!(k::ah_delta_retire(false).unwrap(), 3);
    assert_eq!(k::ah_delta_inert_tasks(true, false, true).unwrap(), 7);
    assert_eq!(k::ah_delta_surface(false, false, 1).unwrap(), 0xff0f172a);
    assert_eq!(k::ah_delta_touch(16).unwrap(), 134);
}
