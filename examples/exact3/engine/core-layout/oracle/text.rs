pub fn copy_trace(value: &str, grid: bool) -> Vec<u32> {
    let mut copy = TextCopy::new(value.len(), grid).unwrap();
    let mut result = Vec::new();
    loop {
        let done = copy.advance(value);
        result.extend([
            done as u32,
            copy.value.len() as u32,
            copy.histogram.as_ref().map_or(0, |h| h.lengths.len()) as u32,
        ]);
        if done {
            break;
        }
    }
    let kept = copy.finish().0.unwrap();
    assert_eq!(kept.value, value);
    result.push(kept.collapsed as u32);
    for &(n, count) in kept.lengths.iter() {
        result.extend([n as u32, count as u32]);
    }
    result
}

pub fn comparison(value: &str, previous: &str) -> Vec<u32> {
    use core::task::Poll;
    let mut pending = None;
    let old = DriverText::from_owned(previous.to_owned());
    let mut result = Vec::new();
    loop {
        let poll = TextEdit::poll(
            &mut pending,
            "test",
            SlotId::initial(1),
            value,
            Some(&old),
            false,
        )
        .unwrap();
        match poll {
            Poll::Pending => {
                let p = pending.as_ref().unwrap();
                let different = p.copy.is_some();
                result.extend([if different { 2 } else { 0 }, p.compared as u32]);
                if different {
                    break;
                }
            }
            Poll::Ready(None) => {
                result.extend([1, value.len() as u32]);
                break;
            }
            Poll::Ready(Some(_)) => unreachable!(),
        }
    }
    result
}
