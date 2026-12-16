// Exercise the linked vocabulary provider on the pinned dataset cases.
// The build-only path never compiles or runs this client.
mod k {
    include!("combined_abi/combined.rs");
}

fn main() {
    for (s, expected) in [
        ("box-shadow 110ms ease", true),
        ("all 1s", false),
        ("box-shadow 1s, opacity 1s", false),
    ] {
        let mut scratch = vec![0.; 99 + 2 * s.len()];
        assert_eq!(
            k::cl_dataset_transition(s.as_bytes(), &mut scratch).unwrap(),
            expected
        );
    }
    for (s, accepted) in [
        (
            "detents(translate, 0, 300, 600, resistance=0.2, scroll=yield)",
            true,
        ),
        ("detents(translate, 300, 100)", false),
        ("tap(); pan(); sequence(0, 1); require-failure(0, 1)", false),
    ] {
        let n = (k::motion_dsl_capacity(s.as_bytes()).unwrap() >> 32) as usize;
        let mut clauses = vec![0.; 121 * n.min(256)];
        let mut edges = vec![0.; 5 * n];
        let mut dst = [0; 1024];
        let len = k::cl_dataset_gesture(s.as_bytes(), &mut clauses, &mut edges, &mut dst).unwrap();
        assert!(len as usize <= dst.len());
        assert_eq!(len == 0, accepted);
    }
    let text = b"0 1px 2px red";
    let mut range = [0; 2];
    assert_eq!(k::cl_dataset_shadow(text, &[], &mut range).unwrap(), 3);
    assert_eq!(&text[range[0] as usize..range[1] as usize], b"red");
    assert_eq!(k::cl_dataset_shadow(text, &[1], &mut range).unwrap(), 0);
    assert_eq!(k::cl_dataset_shadow(text, &[0], &mut range).unwrap(), 1);
    println!("3 transition, 3 gesture and 3 shadow checks passed");
}
