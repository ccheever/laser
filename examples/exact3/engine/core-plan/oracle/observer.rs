// Each worker constructs both indices locally. Include a large test
// charge so a narrowed sum cannot pass on the small geometry cases.
fn observe_indices() -> Vec<(u64, u64)> {
    let mut left = SizeIndex::new(1.).unwrap();
    let mut right = SizeIndex::new(2.).unwrap();
    let origin = work::entries();
    let mut before = origin;
    let mut observations = Vec::new();
    let mut sample = || {
        let now = work::entries();
        observations.push((now - before, now - origin));
        before = now;
    };
    sample();
    left.push_back(Rc::from("a")).unwrap();
    sample();
    right.push_back(Rc::from("b")).unwrap();
    sample();
    left.push_front(Rc::from("c")).unwrap();
    sample();
    assert_eq!(right.row_at(0.5).unwrap(), Some(0));
    sample();
    assert_eq!(left.prefix(2), Some(2.));
    sample();
    work::count(0xffff_ffff);
    sample();
    assert_eq!(left.row_at(1.5).unwrap(), Some(1));
    sample();
    sample();
    observations
}
