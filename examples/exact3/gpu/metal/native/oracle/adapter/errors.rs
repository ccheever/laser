pub(super) fn consumed_payload_refusal(error: &NSError) -> bool {
    use objc2_foundation::NSArray;
    // SAFETY: Foundation exports all four objects for the lifetime of this process.
    let (posix, cocoa, single, multiple) = unsafe {
        (
            objc2_foundation::NSPOSIXErrorDomain,
            objc2_foundation::NSCocoaErrorDomain,
            objc2_foundation::NSUnderlyingErrorKey,
            objc2_foundation::NSMultipleUnderlyingErrorsKey,
        )
    };
    // Object slots lend one Foundation handle per live K frame. Neither
    // pointers nor NSString objects cross the archive classification ABI.
    let mut nodes: [Option<Retained<NSError>>; 9] = std::array::from_fn(|_| None);
    let mut infos: [_; 9] = std::array::from_fn(|_| None);
    let mut lists: [_; 9] = std::array::from_fn(|_| None);
    let mut stack = [0u32; 9];
    let mut request = 0;
    loop {
        let d = stack[0] as usize;
        let node = nodes[d].as_deref().unwrap_or(error);
        let answer = match request {
            0 => u64::from(node.domain().isEqualToString(cocoa)) * 2,
            2 => {
                let domain = node.domain();
                if domain.isEqualToString(posix) {
                    1
                } else if domain.isEqualToString(cocoa) {
                    2
                } else {
                    0
                }
            }
            1 | 3 | 4 => node.code() as u64,
            5 => {
                let info = infos[d].insert(node.userInfo());
                nodes[d + 1] = info.objectForKey(single).and_then(|o| o.downcast().ok());
                u64::from(nodes[d + 1].is_some())
            }
            6 => {
                let info = infos[d].as_ref().unwrap();
                lists[d] = info
                    .objectForKey(multiple)
                    .and_then(|o| o.downcast::<NSArray>().ok())
                    .map(IntoIterator::into_iter);
                u64::from(lists[d].is_some())
            }
            7 => match lists[d].as_mut().unwrap().next() {
                None => 0,
                Some(o) => {
                    nodes[d + 1] = o.downcast().ok();
                    1 + u64::from(nodes[d + 1].is_some())
                }
            },
            8 => u64::from(
                infos[d]
                    .insert(node.userInfo())
                    .objectForKey(single)
                    .is_some(),
            ),
            9 => u64::from(infos[d].as_ref().unwrap().objectForKey(multiple).is_some()),
            10 => return true,
            11 => return false,
            _ => unreachable!("invalid Foundation request"),
        };
        request = gm_errors::gm_native_step(&mut stack, request, answer).unwrap();
        if stack[0] < d as u32 {
            lists[d] = None;
            infos[d] = None;
            nodes[d] = None;
        }
    }
}
