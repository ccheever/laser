    let pack = |c: exact_plan::Code| (u64::from(c.offset) << 32) | u64::from(c.len);
    let mut arms = Vec::new();
    for arm in r.arms.iter() {
        let (child, pane) = crate::bindings::codes(plan, None, Some(arm));
        arms.push((u64::from(pane) << 32) | child.len() as u64);
        arms.extend(child.into_iter().map(pack));
    }
    let mut raw = vec![0; arms.len()+2];
    let size = k::web_viewport_dependencies(pack(r.subject),pack(r.key),&arms,&mut raw).unwrap();
    assert!(size >= 0);
    let navigation = size >> 32 != 0;
    let codes = raw[..size as u32 as usize].iter().map(|&pair| exact_plan::Code {
        offset: (pair >> 32) as u32, len:pair as u32
    }).collect::<Vec<_>>();
