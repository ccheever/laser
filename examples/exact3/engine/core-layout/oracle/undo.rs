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
