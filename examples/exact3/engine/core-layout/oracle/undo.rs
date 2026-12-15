pub fn trace(ops: &[u32]) -> Vec<u32> {
    let mut log = UndoLog::default();
    let mut result = Vec::new();
    for (i, &op) in ops.iter().enumerate() {
        let full = log.full.len();
        let mut action = 0;
        match op {
            1 => log.push(DriverUndo::RootAdded(SlotId::initial(i as u32))),
            2 => {
                if log.pop().is_none() {
                    action = 3;
                }
            }
            _ => (),
        }
        if log.full.len() > full {
            action = 1;
        }
        if log.full.len() < full {
            action = 2;
        }
        result.extend([action, log.len() as u32, log.is_empty() as u32]);
    }
    result
}

// Push fully typed records through the pinned log, observing both the
// LIFO walk and the chronological walk used by retire_values.
pub fn payload_trace(input: &[u32]) -> Vec<u32> {
    use exact_core::layout_seam::{LayoutDriver, LayoutKind};
    let mut driver = super::inspectable_driver();
    let slot = SlotId::initial(7);
    driver.begin();
    assert!(driver
        .mount(slot, None, LayoutKind::Text, &Default::default(), "", None)
        .unwrap());
    let meta = driver.nodes.find(&super::slot_key(slot)).unwrap().clone();
    let mut log = UndoLog::default();
    for r in input[1..].chunks_exact(8) {
        let old = matches!(r[0], 1 | 2).then(|| meta.clone());
        log.push(decode_record(r.try_into().unwrap(), old));
    }
    let mut result = Vec::new();
    let mut append = |x| {
        let (record, hold) = encode_record(x);
        result.extend(record);
        result.push(hold.is_some() as u32);
    };
    if input[0] == 2 {
        while let Some(record) = log.pop() {
            append(record);
        }
        log.settle();
    } else {
        log.full
            .into_iter()
            .chain([log.last])
            .flatten()
            .for_each(append);
    }
    while driver.rollback().is_none() {}
    result
}
