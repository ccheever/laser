    let mut scan = engine_k::te_hyphen_open(cell.try_into().unwrap()).unwrap();
    loop {
        let i = scan.end as usize;
        let mut slot = engine_k::TeFlowSlot { index: scan.end, ..Default::default() };
        let mut mode = 0;
        let mut same = false;
        let mut opens = false;
        if let Some(c) = flow.cells.get(i) {
            slot.byte = selection_index(c.byte());
            slot.packed = c.selection_bits();
            mode = styles[flow.style(i)].white_space as u32;
            same = flow.same_text_item(cell, i);
            opens = flow.opens_inline_at(c.byte());
        }
        let level = levels.get(i).copied().flatten().unwrap_or(255);
        let kind = engine_k::te_hyphen_step(&mut scan, slot, i == flow.cells.len(),
            mode, same, opens, level.into()).unwrap();
        let following = match kind {
            0 => Following::WithinText,
            1 => Following::HangingItem,
            2 => Following::TrailingItem,
            3 => Following::Hidden,
            4 => return None,
            5 => continue,
            _ => unreachable!(),
        };
        return Some((scan.end as usize, following));
    }
