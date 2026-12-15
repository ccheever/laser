let q = p_rule(
    4,
    &p_observe(
        prev_keep_serial,
        a,
        b,
        single_line,
        c_inner,
        c_definite,
        it,
        child_id,
        ctx,
        cold,
    ),
);
if q[0] != 0 {
    let space = ctx.arena.with(child_id, |f| f.key.0);
    cold.record_obs(ColdObs {
        parent: node,
        parent_solver: Solver::Flex,
        parent_run: my_serial,
        child: it.node,
        child_solver: p_solver(q[1]),
        child_run: (q[2] != 0).then_some(it.obs_serial),
        fragment: child_id,
        space,
        ineligible: q[3] != 0,
        measure_unconstrained_block: q[4] != 0,
        intrinsic_sizes: (q[5] != 0).then(|| MinMaxSizes {
            min_content: u(q[6]),
            max_content: u(q[7]),
        }),
    });
}
