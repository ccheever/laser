// Included in the Rust routes probe only. Keep the reader and the six
// split predicates in the original module, even on the generated cases.
use exact_kernel_style::PropId;
use crate::web_persist as persistence;
use serde_json::json;

struct Site {
    raw: exact_plan::Plan,
    site: usize,
    bindings: [usize;3],
    width: usize,
    presentation: usize,
}

impl Site {
    fn new()->Self {
        let src=include_str!("../tests/routes/declared-split.contract")
            .replace("navigationSplit=280","navigationSplit=280 navigationPresentation=\"modal\"");
        let raw=contract::compile(&src).unwrap();
        let plan=Plan::new(&raw);
        let site=(0..plan.nodes.len()).find(|&i|split::modal(&plan,i) && split::width(&plan,i).is_some()).unwrap();
        let bindings=[PropId::NavigationKey,PropId::TestId,PropId::NavigationPresentation].map(|prop|{
            raw.node(exact_plan::NodesId(site as u32)).bindings.iter().find(|&id|{
                let b=raw.binding(id);
                b.kind==exact_plan::BindingKind::Prop && b.id==prop as u16
            }).unwrap().0 as usize
        });
        let width=raw.strings.iter().position(|s|s=="280").unwrap();
        let presentation=raw.strings.iter().position(|s|s=="modal").unwrap();
        Self{raw,site,bindings,width,presentation}
    }
    fn row(&mut self,mask:u32,width:&str,presentation:&str)->(Input,Vec<u8>){
        // Toggle binding presence without reimplementing any site decision.
        for (bit,prop) in [PropId::NavigationKey,PropId::NavigationBack,PropId::NavigationPresentation].iter().enumerate(){
            self.raw.bindings.to_mut()[self.bindings[bit]].id=if mask&(1<<bit)!=0{*prop as u16}else{PropId::TestId as u16};
        }
        self.raw.strings.set(self.width,width);
        self.raw.strings.set(self.presentation,presentation);
        site_row(&Plan::new(&self.raw),self.site)
    }
}
fn site_row(plan:&Plan,i:usize)->(Input,Vec<u8>){
    let mut flags=vec![split::pane(plan,i) as u8,split::is_placeholder(plan,i) as u8,
        split::modal(plan,i) as u8,split::owns_modal_presentation(plan,i) as u8,
        split::owns_property(plan,i,PropId::NavigationSplit) as u8,
        split::owns_property(plan,i,PropId::NavigationPresentation) as u8];
    flags.extend(split::width(plan,i).unwrap_or(0.).to_le_bytes());
    (Input::split_site(plan,i),flags)
}
fn settings_row(plan:&Plan,ns:&str,name:&str,key:&str)->(Input,String){
    let mut input=Input::default();
    input.text(ns);
    input.m.push(plan.slots.len() as u32);
    for slot in &plan.slots{
        input.m.push(slot.persist as u32|((slot.owner.is_some() as u32)<<1));
        input.text(plan.str(slot.name));
    }
    input.text(name);
    input.m.push(1);
    input.text(key);
    let manifest=json!({"web_settings":{"namespace":ns,"version":1,"slots":{(name):{"from":[{"key":key}]}}}});
    (input,persistence::Settings::read(&manifest,plan).err().unwrap_or_default())
}
fn with_slot(raw:&mut exact_plan::Plan,index:usize,mask:u32){
    raw.slots[index].persist=mask&1!=0;
    raw.slots[index].owner=(mask&2!=0).then_some(exact_plan::ArmsId(0));
}
fn sample_guards(){
    let mut site=Site::new();
    for mask in 0..8 {
        for key in ["modal","sheet","modal ",""] {
            for width in ["","none","280","placeholder","-0","NaN","+inf","1e-400","5e-324","\u{3000}0.5\n"] {
                let (input,flags)=site.row(mask,width,key);
                input.record("split_site",&flags);
            }
        }
    }
    let id=site.raw.slots.iter().position(|s|site.raw.str(s.name)=="label").unwrap();
    for mask in 0..4{
        with_slot(&mut site.raw,id,mask);
        let plan=Plan::new(&site.raw);
        for key in ["old","exact:settings", "exact:settings:", "exact:settings:x", ""]{
            let (input,answer)=settings_row(&plan,"app_1","label",key);
            input.record("settings_read",answer.as_bytes());
        }
    }
}
