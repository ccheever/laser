pub(crate) struct NameGuards {
    pub(super) tags: Vec<u8>,
    pub(super) rows: Vec<u32>,
    pub(super) store: Vec<u8>,
}

pub(super) const SPARSE_NAME_GUARDS: u32 = u32::MAX;

pub(super) fn name_guards<'a>(plan: &'a Plan<'_>) -> &'a NameGuards {
    plan.facts.name_guards.get_or_init(|| {
        let mut cache=NameGuards{tags:vec![],rows:vec![],store:vec![]};
        let view=plan_view::view(plan);
        let baked=baked_columns(plan);
        let component=(0..plan.regions.len())
            .map(|i|plan.is_component_region(exact_plan::RegionsId(i as u32)) as u8).collect::<Vec<_>>();
        for (i,row) in plan.regions.iter().enumerate() {
            let mut direct=-1;
            let mut indirect=-1;
            let mut name="";
            let mut empty=false;
            let tag=loop {
                match regions_k::web_regions_guard_step(row.kind==RegionKind::When,direct,indirect,empty).unwrap() {
                    5=>{
                        let s=direct_name_guard(plan,row.subject);
                        direct=s.is_some() as i32;
                        name=s.unwrap_or_default();
                        if direct==1 {
                            empty=match regions_k::web_regions_quiet(&view.nodes,&view.regions,&view.arms,
                                &baked,&component,i.try_into().unwrap()).unwrap() {
                                0=>false,1=>true,_=>panic!("invalid guard view"),
                            };
                        }
                    }
                    6=>indirect=route_name_guard(plan,row.subject).map_or(0,|s|1+s as i32),
                    tag=>break tag as u8,
                }
            };
            cache.tags.push(tag);
            cache.rows.extend([row.parent.map_or(0,|x|x.0+1),row.arm.map_or(0,|x|x.0+1),
                               cache.store.len().try_into().unwrap(),name.len().try_into().unwrap()]);
            cache.store.extend_from_slice(name.as_bytes());
        }
        cache
    })
}

pub(crate) fn route_candidates(plan:&Plan,parent:Option<exact_plan::NodesId>,arm:Option<exact_plan::ArmsId>)->Option<Vec<usize>>{
    let keys=plan.facts.route_arms.as_ref()?.keys().copied().collect::<Vec<_>>();
    let g=name_guards(plan);
    #[cfg(test)]
    let scan=plan.facts.publication_work.scan_route_siblings;
    #[cfg(not(test))]
    let scan=false;
    let mut dst=vec![0;g.tags.len()];
    let n=regions_k::web_regions_site(&g.tags,&g.store,&g.rows,&keys,parent.map_or(0,|p|p.0+1),
        arm.map_or(0,|a|a.0+1),scan,&mut dst).unwrap();
    if n== -2 {return None;}
    Some(dst[..usize::try_from(n).unwrap()].iter().map(|&i|i as usize).collect())
}

