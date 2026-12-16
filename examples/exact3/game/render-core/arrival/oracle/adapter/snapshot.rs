#[cfg(debug_assertions)]
fn saved_draw(
    saved: &[RetainedDraw],
    owner: &exact_game_core::Owner,
    pose: bool,
) -> Option<k::RcRetainedDraw> {
    fn parts(owner: &exact_game_core::Owner) -> (u32, u32, u32, &[u8]) {
        use exact_game_core::Owner;
        match owner {
            Owner::Entity(e) => (0, e.index, e.generation, &[]),
            Owner::Instance { scope: (a, b), key } => (1, *a, *b, key.as_ref()),
        }
    }
    let (tag, a, b, key) = parts(owner);
    for (i, (old, _, _)) in saved.iter().enumerate() {
        let (prior, x, y, bytes) = parts(old);
        let drawn = k::rc_arrival_snapshot(
            tag,
            a,
            b,
            key,
            prior,
            x,
            y,
            bytes,
            i.try_into().unwrap(),
            pose,
        )
        .unwrap();
        if drawn.owner != u32::MAX {
            return Some(drawn);
        }
    }
    None
}
