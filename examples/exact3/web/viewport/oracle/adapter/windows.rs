// The window owner supplies admitted pitch. Its selection module decides
// which enclosing lists count and whether virtualized sites remain.
struct Tree {
    nodes:Vec<u32>, regions:Vec<u32>, owners:Vec<u32>, sites:Vec<u32>,
}
impl Tree {
    fn new(plan:&Plan)->Self {
        let pair=|n:Option<exact_plan::NodesId>,a:Option<exact_plan::ArmsId>|{
            [n.map_or(0,|n| n.0+1),a.map_or(0,|a| a.0+1)]
        };
        Self {
            nodes:plan.nodes.iter().flat_map(|n|pair(n.parent,n.arm)).collect(),
            regions:plan.regions.iter().flat_map(|r|pair(r.parent,r.arm)).collect(),
            owners:plan.arms.iter().map(|a|a.region.0).collect(),
            sites:vec![0;plan.nodes.len()],
        }
    }
}
fn contained(plan:&Plan,id:usize,tree:&mut Tree)->bool {
    use exact_kernel_style::NodeType;
    let n=k::web_viewport_ancestry(id as u32,&tree.nodes,&tree.regions,&tree.owners,&mut tree.sites).unwrap();
    let ancestors=tree.sites[..usize::try_from(n).unwrap()].iter().map(|&i|{
        let site=exact_plan::NodesId(i);
        match NodeType::from_wire(plan.node(site).node_type){
            Some(NodeType::List)=>4 | ((crate::list_window::pitch(plan,site).is_some() as u32)<<8),
            Some(NodeType::ScrollView)=>3,
            _=>0
        }
    }).collect::<Vec<_>>();
    let answer=k::window::web_window_contains(&ancestors,2).unwrap();
    // CHECK_REGION
    answer
}

fn containment(plan:&Plan)->bool {
    let sites=plan.nodes.iter().enumerate().map(|(i,n)| {
        let admitted=crate::list_window::pitch(plan,exact_plan::NodesId(i as u32)).is_some();
        let prop=n.bindings.iter().any(|id|{
            let b=plan.binding(id);
            b.kind==exact_plan::BindingKind::Prop && b.id==exact_kernel_style::PropId::Virtualized as u16
        });
        admitted as u8 | ((prop as u8)<<1)
    }).collect::<Vec<_>>();
    let answer=k::window::web_window_summary(&sites).unwrap()&2!=0;
    // CHECK_CONTAINMENT
    answer
}
