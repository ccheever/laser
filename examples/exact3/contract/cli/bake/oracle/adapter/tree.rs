pub(super) fn new(plan: &'a Plan, eval: &'a BakeEval) -> Self {
    let input = crate::tree_loan::pack(plan);
    let mut dst = vec![0; input.len() * 2];
    let n = cli_k::cli_tree_builder_new(&input, &mut dst).expect("K tree trap");
    let mut words = dst[..usize::try_from(n).expect("K tree loan")]
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()));
    let each_by_parent = words
        .by_ref()
        .take(plan.nodes.len())
        .map(|i| (i != !0).then_some(RegionsId(i)))
        .collect();
    let mut children_by_parent = HashMap::new();
    let items = plan.nodes.len()
        + plan.regions.len()
        + plan.component_uses.len()
        + plan.component_slots.len();
    for _ in 0..items {
        let parent = words.next().unwrap();
        let arm = words.next().unwrap();
        let kind = words.next().unwrap();
        let id = words.next().unwrap();
        let item = match kind {
            0 => ChildItem::Node(NodesId(id)),
            1 => ChildItem::Region(RegionsId(id)),
            2 => ChildItem::Use(ComponentUsesId(id)),
            3 => ChildItem::Slot(id),
            _ => panic!("invalid K child item"),
        };
        let key = (
            (parent != !0).then_some(NodesId(parent)),
            (arm != !0).then_some(ArmsId(arm)),
        );
        children_by_parent
            .entry(key)
            .or_insert_with(Vec::new)
            .push(item);
    }
    let mut slots_by_owner = HashMap::new();
    while let Some(arm) = words.next() {
        slots_by_owner
            .entry(ArmsId(arm))
            .or_insert_with(Vec::new)
            .push(SlotsId(words.next().unwrap()));
    }
    Self {
        plan,
        eval,
        ops: Vec::new(),
        next_id: 1,
        roots: Vec::new(),
        sites: HashMap::new(),
        journal: Vec::new(),
        children_by_parent,
        slots_by_owner,
        each_by_parent,
    }
}
