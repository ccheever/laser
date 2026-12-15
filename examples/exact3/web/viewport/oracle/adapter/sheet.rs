#[derive(Default)]
pub(crate) struct Sheet {
    nodes:Vec<u64>, bindings:Vec<u64>, styles:Vec<u64>, pub css:String,
}
fn add(rows:&mut Vec<u64>,key:u64){
    let count=u32::try_from(rows.len()).unwrap();
    rows.push(0);
    let end=k::web_viewport_insert(rows,count,key).unwrap();
    rows.truncate(usize::try_from(end).unwrap());
}
fn pair(site:u32,id:StyleId)->u64 { (u64::from(site)<<32)|id as u64 }

impl Sheet {
    pub fn marks(&self,site:u32)->bool {k::web_viewport_membership(&self.nodes,site.into()).unwrap()}
    pub fn binding(&self,id:u32)->bool {k::web_viewport_membership(&self.bindings,id.into()).unwrap()}
    pub fn style(&self,site:u32,id:StyleId)->bool {k::web_viewport_membership(&self.styles,pair(site,id)).unwrap()}
}

fn mount_visible_arms(plan:&mut exact_plan::Plan,visibility:Vec<(usize,Option<ArmsId>)>) {
    let pack=|arm:Option<ArmsId>|arm.map_or(0,|a|a.0+1);
    let unpack=|arm:u32|arm.checked_sub(1).map(ArmsId);
    let mut moves=vec![0;plan.regions.len()];
    let mut siblings=vec![0;plan.regions.len()];
    for &(i,arm) in &visibility {moves[i]=pack(arm);}
    let (mut arms,mut orders):(Vec<_>,Vec<_>)=plan.regions.iter().map(|r|(pack(r.arm),r.order))
        .chain(plan.nodes.iter().map(|n|(pack(n.arm),n.order))).unzip();
    assert_eq!(k::web_viewport_relocate(plan.arms.len() as u32,&moves,&mut arms,&mut orders,&mut siblings).unwrap(),0);
    let mut changed=arms.into_iter().zip(orders);
    for r in &mut plan.regions {
        let (arm,order)=changed.next().unwrap();
        (r.arm,r.order)=(unpack(arm),order);
    }
    for n in plan.nodes.to_mut() {
        let (arm,order)=changed.next().unwrap();
        (n.arm,n.order)=(unpack(arm),order);
    }
    let yes=literal(plan,&Value::Bool(true));
    for (id,_) in visibility {
        plan.regions[id].subject=yes;
        if let Some(start)=siblings[id].checked_sub(1) {
            let mut clone=plan.regions[id].clone();
            clone.order+=1;
            clone.arms=exact_plan::ArmsRange{start,len:2};
            let region=exact_plan::RegionsId(plan.regions.len() as u32);
            plan.regions.push(clone);
            plan.arms.extend([exact_plan::ArmsRow{region},exact_plan::ArmsRow{region}]);
        }
    }
}
