    let mut at = u32::try_from(*cursor).unwrap();
    loop {
        let result = engine_k::te_walk_advance(
            flow.cells.len().try_into().unwrap(),
            flow.text.len().try_into().unwrap(),
            at,
            flow.byte(at as usize).try_into().unwrap(),
            byte.try_into().unwrap(),
        ).unwrap();
        at = result as u32;
        if result >> 32 == 0 {
            *cursor = at as usize;
            return *cursor;
        }
    }
}
