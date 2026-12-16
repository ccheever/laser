fn stylesheet(plan: &Plan) -> String {
    use crate::windows_k as k;
    let included = |n: &exact_plan::NodesRow| crate::regions::included(plan, n.parent, n.arm);
    let cards=Cards::new(plan);
    let styles=cards.styles;
    let symbols=leading_rows(plan,&cards);
    let mut words = Vec::new();
    let mut data = Vec::new();
    let mut has_top = false;
    let mut direction = false;
    let mut add = |site: usize, kind: u32, value: String| {
        words.extend([site as u32, kind, data.len() as u32, value.len() as u32]);
        data.extend_from_slice(value.as_bytes());
    };
    for (site, n) in plan.nodes.iter().enumerate().filter(|(_, n)| included(n)) {
        has_top |=
            cards.card(site).is_some() && top(plan, &n);
        direction |= crate::mode::style(plan, &n, StyleId::Direction).is_some();
        if cards.sites[site].marked!=0 {
            if let Some(pad) = padding_bottom(plan, &n).filter(|p| !p.is_empty()) {
                add(site, 0, pad);
            }
        }
    }
    for site in &symbols {
        let n = plan.node(*site);
        if says(plan, &n, &[StyleId::ColumnGap]) {
            if let Some(gap) = fixed_length(plan, &n, StyleId::ColumnGap) {
                add(site.0 as usize, 1, gap);
            }
        }
    }
    let flags = k::flags(&[cards.ids().next().is_some(), has_top, direction, !symbols.is_empty()]);
    k::bytes("sheet", |dst| {
        k::web_grouped_emit(styles, flags, &words, &data, dst).unwrap()
    })
}

fn symbol(plan: &Plan, cards: &Cards, site: usize, source: &str) -> Option<(NodesId, &'static str)> {
    let n = plan.node(NodesId(site as u32));
    let owner=NodesId(cards.sites[site].owner);
    let parent=cards.sites.get(owner.0 as usize)?;
    let sized = says(
        plan,
        &n,
        &[StyleId::Width, StyleId::Height, StyleId::ObjectFit],
    );
    match crate::windows_k::web_grouped_symbol_mark(
        source.as_bytes(),
        parent.marked!=0,
        sized,
    )
    .unwrap()
    {
        0 => None,
        1 => Some((owner, "lead")),
        2 => Some((owner, "accessory")),
        _ => unreachable!(),
    }
}

pub(crate) fn row(plan: &Plan, site: usize) -> String {
    let n = plan.node(NodesId(site as u32));
    let flags = crate::windows_k::flags(&[
        top(plan, &n),
        bottom(plan, &n),
        padding_bottom(plan, &n).is_some_and(|s| !s.is_empty()),
        says(plan, &n, &[StyleId::ColumnGap]),
    ]);
    crate::windows_k::bytes("row", |dst| {
        crate::windows_k::web_grouped_row(site as u32, flags, dst).unwrap()
    })
}

pub(crate) fn selected(plan: &exact_plan::Plan) -> bool {
    kg::web_grouped_view_selected(&shared::view(plan).bindings).unwrap()
}

fn runs(plan:&Plan,cards:&Cards,card:NodesId)->Result<(),usize>{
    let v=&cards.view;
    let baked=shared::baked(plan.regions.len(),plan.baked_arms().iter().map(|(id,&arm)|(id.0 as usize,arm as usize)));
    let components:Vec<_>=(0..plan.regions.len()).map(|i|plan.is_component_region(exact_plan::RegionsId(i as u32)) as u8).collect();
    let facts=plan.regions.iter().flat_map(|r|match crate::expr::constant(plan,r.subject,&Default::default()){
        Some(Value::Bool(on))=>[1,on as u32],
        Some(Value::Option(v))=>[2,v.is_some() as u32],
        Some(Value::List(items))=>[3,items.len() as u32],
        _=>[0,0],
    }).collect::<Vec<_>>();
    let kinds=[RegionKind::When as u32,RegionKind::Match as u32,RegionKind::Each as u32];
    let mut words=vec![0;3*(plan.nodes.len()+2*plan.regions.len()+plan.arms.len())];
    let count=kg::web_grouped_program(&v.nodes,&v.regions,&v.arms,&baked,&components,&facts,&kinds,card.0,&mut words).unwrap();
    words.truncate(count.try_into().unwrap());
    kg::observed("program");
    for row in words.chunks_exact_mut(3).filter(|r|r[0]==0) {
        let n=plan.node(NodesId(row[1]));
        let site=cards.sites[row[1] as usize];
        let (show,hide)=visibility(plan,&n);
        let aria=site.hidden!=shared::NONE && crate::expr::constant(plan,
            plan.binding(BindingsId(site.hidden)).expr,&Default::default())==Some(Value::Bool(true));
        row[2]=kg::flags(&[show,hide,top(plan,&n),site.marked!=0,bottom(plan,&n),aria]);
    }
    let answer=kg::web_grouped_runs(&words).unwrap();
    kg::observed("runs");
    match answer { -1=>Ok(()), site=>Err(site.try_into().unwrap()) }
}
