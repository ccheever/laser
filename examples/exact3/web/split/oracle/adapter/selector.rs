fn selector_rows(plan: &Plan, region: usize) -> (Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,Vec<u32>,[u32;4]) {
    let ops = |code| exact_plan::bytecode::instructions(plan.code(code))
        .map(|i| i.ok().map(|i| [i.op as u32,i.args[0] as u32]))
        .collect::<Option<Vec<_>>>().unwrap_or_default().into_iter().flatten().collect::<Vec<_>>();
    let r=&plan.regions[region];
    let test=ops(r.subject);
    let mut code=vec![];
    let routes=plan.routes.iter().map(|r|r.name.0).collect();
    let nodes=plan.nodes.iter().flat_map(|n|[n.parent.map_or(0,|p|p.0+1),n.arm.map_or(0,|a|a.0+1)]).collect();
    let mut arms=vec![];
    for a in plan.arms.iter() {
        let row=plan.region(a.region);
        let body=ops(row.subject);
        let flags=(row.kind==RegionKind::Each) as u32 | ((crate::route_scroll::entry_tabs(plan,a.region).is_some() as u32)<<1);
        arms.extend([row.parent.map_or(0,|p|p.0+1),row.arm.map_or(0,|a|a.0+1),flags,
                     code.len() as u32,body.len() as u32]);
        code.extend(body);
    }
    let mut derives=vec![];
    for d in plan.derives.iter() {
        let body=ops(d.body);
        derives.extend([d.owner.is_some() as u32,code.len() as u32,body.len() as u32]);
        code.extend(body);
    }
    #[cfg(test)]
    let seeds=plan.facts.publication_work.any_route_test as u32 | ((plan.facts.publication_work.item_frame_zero as u32)<<1);
    #[cfg(not(test))]
    let seeds=0;
    let args=[plan.router.map_or(u32::MAX,|r|r.0),r.parent.map_or(0,|n|n.0+1),r.arm.map_or(0,|a|a.0+1),seeds];
    (test,routes,nodes,arms,derives,code,args)
}
