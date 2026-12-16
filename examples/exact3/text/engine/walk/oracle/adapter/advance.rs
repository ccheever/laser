    let mut at = *cursor;
    loop {
        let result = engine_k::te_walk_advance(
            index(flow.cells.len()),
            index(flow.text.len()),
            at.try_into().unwrap(),
            index(flow.byte(at)),
            byte.try_into().unwrap(),
        ).unwrap();
        at = result.at.try_into().unwrap();
        if result.more == 0 {
            *cursor = at;
            return at;
        }
    }
}
