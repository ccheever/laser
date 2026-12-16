// Facts owns the buffers for this generation. K initializes and queries the
// ordered prefix. Neither the pinned tree nor the Rust tests are edited.
#[derive(Default,Debug,Clone)]
pub(crate) struct WindowRows {
    nodes: Vec<k::WebWindowsLink>,
    arms: Vec<k::WebWindowsLink>,
    entries: Vec<k::WebWindowsEntry>,
}
fn link(parent:Option<NodesId>,arm:Option<exact_plan::ArmsId>,kind:u32)->k::WebWindowsLink{
    k::WebWindowsLink{parent:parent.map_or(u32::MAX,|x|x.0),arm:arm.map_or(u32::MAX,|x|x.0),kind}
}
impl WindowRows {
    fn chain(&self,parent:Option<NodesId>,arm:Option<exact_plan::ArmsId>,mode:u32,path:&mut [u32])->usize{
        let l=link(parent,arm,0);
        let n=k::web_window_chain(&self.nodes,&self.arms,&self.entries,l.parent,l.arm,mode,path).unwrap();
        n.try_into().unwrap()
    }
    fn find(&self,site:u32)->Option<&k::WebWindowsEntry>{
        let slot=k::web_window_find(&self.entries,site).unwrap();
        slot.checked_sub(1).map(|i|&self.entries[i as usize])
    }
    fn is_empty(&self)->bool{self.entries.is_empty()}
    #[cfg(test)]
    fn len(&self)->usize{self.entries.len()}
    #[cfg(test)]
    fn values(&self)->impl Iterator<Item=Window> + '_{self.entries.iter().map(unpack_entry)}
    #[cfg(test)]
    fn first_key_value(&self)->Option<(&u32,&k::WebWindowsEntry)>{
        self.entries.first().map(|row|(&row.site,row))
    }
}
fn windows<'a>(plan:&'a Plan)->&'a WindowRows {
    plan.facts.list_windows.get_or_init(|| {
        let v=view(plan);
        let mut nodes=vec![Default::default();plan.nodes.len()];
        let mut arms=vec![Default::default();plan.arms.len()];
        let mut ids=vec![0;nodes.len()];
        let n=usize::try_from(k::web_window_links(&v.nodes,&v.regions,&v.arms,&v.bindings,&v.handlers,&v.actions,&mut nodes,&mut arms,&mut ids).unwrap()).unwrap();
        k::observed("links");
        let mut table=WindowRows{nodes,arms,entries:vec![Default::default();n]};
        let mut used=0;
        let mut index=None;
        for &site in &ids[..n] {
            if crate::routes::split::pane(plan,site as usize){continue}
            let node=plan.node(NodesId(site));
            if let Some((root,draft,tag,a,b))=admit(index.get_or_insert_with(||WindowIndex::new(plan,&v)),&table,plan,NodesId(site),&node) {
                assert!(k::web_window_publish(&mut table.entries,used,site,root,&draft,tag,a,b).unwrap());
                used+=1;
                k::observed("publish_window");
            }
        }
        table.entries.truncate(used as usize);
        table
    })
}
pub(crate) fn pitch(plan:&Plan,id:NodesId)->Option<Window>{
    windows(plan).find(id.0).map(unpack_entry)
}
fn unpack_entry(r:&k::WebWindowsEntry)->Window{
    let mask=r.flags;
    let items=k::web_window_items(r.site+1,mask,u32::from(r.tag!=0),mask&(1<<22)!=0).unwrap();
    Window{
        pitch:f64::from_bits(r.pitch),port:(r.port!=0).then(||f64::from_bits(r.port)),
        measured:mask&8!=0,document:mask&1!=0,pins:mask&64!=0,fragments:mask&16384!=0,
        patch_items:items.patch_items!=0,fragment_children:items.fragment_children!=0,
        start:mask&2048!=0,end:mask&4096!=0,scroll:mask&8192!=0,edge_margin:mask&262144!=0,
        margin:unpack(r.tag,r.before,r.after),lazy:mask&(1<<20)!=0,recycle:mask&(1<<21)!=0,
        item_only_key:items.item_only_key!=0,row_root:r.root as usize,
    }
}
