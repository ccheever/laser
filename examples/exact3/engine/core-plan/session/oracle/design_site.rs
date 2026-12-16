use exact_plan::NodesId;
struct Mounted(Option<NodesId>);
struct Core(Option<u32>);
struct Design { repeated:Option<(u32,u64)>, mounted:Mounted, core:Core }
impl Mounted {
    fn node(&self,_:u32)->Option<NodesId>{self.0}
}
impl Core {
    fn declaration(&self,_:u32)->Option<u32>{self.0}
}
impl Design {
    fn occurrence(&self,_:u32)->Option<&(u32,u64)>{self.repeated.as_ref()}
}
include!("original_design.rs");

pub fn cases() {
    for r in [None,Some(0),Some(17),Some(u32::MAX)] {
        for fixed in [None,Some(0),Some(18),Some(u32::MAX)] {
            for declared in [None,Some(0),Some(19),Some(u32::MAX-1),Some(u32::MAX)] {
                let d=Design{repeated:r.map(|id|(id,71)),mounted:Mounted(fixed.map(NodesId)),core:Core(declared)};
                let mut expected=vec![0,0];
                for (_,id,ctx) in d.resolve(7) {
                    expected[0]=id.0 as u64+1;
                    expected[1]=ctx.unwrap_or(0);
                }
                let args=[r,fixed,declared].map(|id|id.map_or(0,|v|v as u64+1));
                super::record("design_site_0",193,"",&args,&[71],0,&expected);
            }
        }
    }
}
