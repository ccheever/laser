let mut d = p_resolve(it, prev, cold);
let tree = ctx.tree;
let ch = it.node;
let info = tree.node_info(ch);
let mut held = None;
loop {
    let q = p_rule(6, &d);
    match q[0] {
        0 => {
            it.set_obs_reused_prev(q[2] != 0);
            return None;
        }
        1 => {
            held = ctx.arena.reuse_child_if_matches(
                prev.unwrap(),
                idx,
                ch,
                info.epoch,
                child_space,
                info.deps,
                info.hints,
            )
        }
        2 => {
            held = cold.lookup_cached(
                ctx.arena,
                ch,
                p_solver(q[1]),
                child_space,
                info.deps,
                info.hints,
                info.epoch,
            )
        }
        3 => {
            let prior = prev
                .and_then(|pf| ctx.arena.prev_child_at(pf, idx, ch))
                .map(|p| p.0);
            held = solve_child_container(
                ch,
                it.child_display,
                child_space,
                provisional,
                ctx,
                cold,
                prior,
                budget,
                depth,
                q[3] != 0,
            );
            let run = cold.last_serial();
            d[7] = run as u32;
            d[8] = (run >> 32) as u32;
        }
        4..=6 => {
            it.set_obs_reused_prev(q[2] != 0);
            it.obs_serial = p_serial(q[4], q[5]);
            return held;
        }
        _ => unreachable!(),
    }
    d[3 + q[0] as usize] = if held.is_some() { 1 } else { 2 };
}
