#[test]
fn cd_trace_due() {
    use Due::*;
    let mut tree = Deadlines::new(3);
    let tag = |k| match k {
        None => (0,0,0),
        Some((at, due)) => {
            let (kind,index) = match due {
                Then(i) => (1,i), Queue(i) => (2,i), Timer(i) => (3,i),
                Poll(i) => (4,i), LiveTime => (5,0)
            };
            (at,kind,index)
        }
    };
    for (index,key) in [
        (0, Some((u64::MAX,LiveTime))), (2,Some((5,Poll(3)))),
        (1,Some((5,Then(1)))),(0,Some((5,Then(0)))),(2,Some((4,Timer(2)))),
        (2,None),(0,Some((5,Queue(1)))),(1,None),(0,None)
    ] {
        tree.set(index,key);
        println!("CDV due {index} {:?} {:?}",tag(key),tag(tree.first()));
    }
}
