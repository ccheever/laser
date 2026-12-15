pub(crate) fn history_scroll_input(plan:&Plan,kinds:&[usize],retained:bool,task:bool,carry:bool,private:bool,
    (keep_rows,document_window):(bool,bool))->crate::history_input::Input {
    let svg = plan.nodes.iter().enumerate().any(|(site,node)| {
        crate::routes::split::pane(plan,site) && exact_kernel_style::NodeType::from_wire(node.node_type)
            .is_some_and(|kind|matches!(crate::projection::nodes::disposition(kind),
                crate::projection::nodes::Disposition::Element(_,crate::projection::nodes::SVG)))
    });
    let mut input=crate::history_input::Input::new(&[retained as u32,task as u32,carry as u32,private as u32,
        keep_rows as u32,document_window as u32,crate::routes::split::selected(plan) as u32,
        (!plan.route_splits.is_empty()) as u32,svg as u32,crate::routes::expanded(plan) as u32,
        plan.facts.tx_split as u32,shared_paths(plan,kinds) as u32]);
    input.data=private_pattern(plan).unwrap_or_default().into_bytes();
    input.m.extend(crate::history_input::Input::selector(plan,kinds,false).m);
    input
}
