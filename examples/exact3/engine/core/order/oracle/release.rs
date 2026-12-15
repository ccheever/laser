// Included in the scratch copy so the test can share a proper subtree.
pub(super) fn release_trace() {
    use std::{
        future::Future,
        pin::pin,
        task::{Context, Waker},
    };
    let mut cx = Context::from_waker(Waker::noop());
    let mut nodes: Vec<_> = (0..64)
        .map(|i| {
            Rope::leaf(Span {
                source: Source::Children(Rc::from([SlotId::initial(i + 7)])),
                start: 0,
                len: 1,
            })
        })
        .collect();
    for i in 0..63 {
        nodes.push(Rope::fork(nodes[i * 2].clone(), nodes[i * 2 + 1].clone()));
    }
    let root = nodes.pop().unwrap();
    let right = ChildOrder(nodes.pop().unwrap());
    drop(nodes);
    let mut walk = pin!(root.drop_async());
    let mut data = vec![walk.as_mut().poll(&mut cx).is_ready() as u32];
    assert_eq!(data, [0]);
    data.push(walk.as_mut().poll(&mut cx).is_ready() as u32);
    assert_eq!(data, [0, 1]);
    data.push(right.get(31).unwrap().slot);
    let mut walk = pin!(right.drop_async());
    data.push(walk.as_mut().poll(&mut cx).is_ready() as u32);
    super::save("retire", data);
}
