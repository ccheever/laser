    c.charge_work(3, c.near.probes(), c.near.spent());
    let totals = c.work.get();
    let work = Work {
        tokens: totals.tokens,
        values: totals.values,
        probes: totals.probes,
        nodes: totals.nodes,
        near: totals.near,
        joined: totals.joined,
    };
