// Read-only validated plan projection. All variable fields use byte offsets.
use exact_plan::Plan;
use std::path::Path;
pub const NONE: u32 = u32::MAX;
pub fn put(dst: &mut Vec<u8>, n: u32) {dst.extend(n.to_le_bytes())}
pub fn size(n: usize) -> u32 {n.try_into().unwrap()}
pub fn bytes(dst: &mut Vec<u8>, data: &[u8]) {
    put(dst,size(data.len()));
    dst.extend(data);
}
pub fn string(dst: &mut Vec<u8>, data: Option<&str>) {
    match data {Some(s)=>bytes(dst,s.as_bytes()), None=>put(dst,NONE)}
}
fn patch(dst: &mut [u8], at: usize, n:u32) {dst[at..at+4].copy_from_slice(&n.to_le_bytes())}
fn point(dst:&mut [u8], at:usize) {patch(dst,at,size(dst.len()))}
pub fn plan_rows(plan:&Plan) -> Vec<u8> {
    let mut p=Vec::new();
    let nb=24+28*plan.nodes.len();
    let na=nb+20*plan.bindings.len();
    for n in [size(plan.nodes.len()),size(plan.arms.len()),plan.router.is_some() as u32 + 2*u32::from(cfg!(exact_scene_admission)),
              size(nb),size(plan.bindings.len()),size(na)] {put(&mut p,n)}
    p.resize(na,0);
    for arm in plan.arms.iter(){
        let r=plan.region(arm.region);
        put(&mut p,r.parent.map_or(NONE,|v|v.0));
        put(&mut p,r.arm.map_or(NONE,|v|v.0));
    }
    let mut provider=super::Domains::new(plan);
    for (i,n) in plan.nodes.iter().enumerate(){
        let at=24+28*i;
        for (j,x) in [n.node_type as u32,n.parent.map_or(NONE,|v|v.0),n.arm.map_or(NONE,|v|v.0),
                    n.bindings.start,n.bindings.len].into_iter().enumerate(){patch(&mut p,at+4*j,x)}
        point(&mut p,at+20);
        put(&mut p,n.handlers.len);
        p.extend(n.handlers.iter().map(|h|plan.handler(h).event as u8));
        point(&mut p,at+24);
        let ancestors=provider.ancestors(plan,&n);
        put(&mut p,size(ancestors.len()));
        for x in ancestors {put(&mut p,x)}
    }
    for (i,b) in plan.bindings.iter().enumerate(){
        let at=nb+20*i;
        patch(&mut p,at,b.kind as u32);
        patch(&mut p,at+4,b.id.into());
        point(&mut p,at+8);
        bytes(&mut p,plan.read_code(plan.code(b.expr)).0);
        let (closed,words)=provider.words(plan,i,&b);
        patch(&mut p,at+12,closed as u32);
        point(&mut p,at+16);
        put(&mut p,size(words.len()));
        let start=p.len();
        p.resize(start+4*words.len(),0);
        for (j,v) in words.iter().enumerate(){
            point(&mut p,start+4*j);
            bytes(&mut p,v.as_bytes());
        }
    }
    p
}

pub struct Providers<'a> {
    pub plan:&'a Plan,
    pub app:&'a Path,
    pub manifest:Option<contract::Manifest>,
    pub log:Vec<u8>,
}
impl<'a> Providers<'a> {
    pub fn new(plan:&'a Plan,app:&'a Path)->Self {Self{plan,app,manifest:None,log:vec![]}}
    pub fn complete(&mut self,op:u32,flags:u32)->Vec<u8>{
        use crate::{build as b,selection as s};
        use exact_core_link as cl;
        let mut data=vec![];
        let plan=self.plan;
        let app=self.app;
        let a=flags&1!=0;
        let second=flags&2!=0;
        let manifest=||&self.manifest.as_ref().unwrap().json;
        let error=|d:&mut Vec<u8>,s:Option<String>| string(d,s.as_deref());
        match op {
            1=>match contract::Manifest::read(app){
                Err(msg)=>string(&mut data,Some(&msg)),
                Ok(m)=>{
                    string(&mut data,None);
                    // A typed root projection. Scalars and arrays have no object cardinality.
                    if let Some(fields)=m.json.as_object(){
                        for (key,v) in fields {
                            string(&mut data,Some(key));
                            put(&mut data,v.as_object().map_or(NONE,|obj|size(obj.len())));
                        }
                    }
                    self.manifest=Some(m);
                }
            }
            2=>error(&mut data,b::haptics::Patterns::for_plan(app,manifest(),plan).err()),
            3=>data.push(s::needs_tier2_text(plan) as u8),
            4=>data.push(s::app_drawers_requested(plan,app,false) as u8),
            5=>error(&mut data,b::clipboard::select(plan,manifest(),a).err()),
            6=>if let Some((key,message))=b::sharing::command_refusal(plan,a,second){
                string(&mut data,Some(key)); string(&mut data,Some(message));
            },
            7=>for r in s::kind_refusals(plan,a){
                for t in [r.key,r.description,r.guidance]{string(&mut data,Some(&t))}
                put(&mut data,size(r.nodes.len()));
                for id in r.nodes {put(&mut data,id.0)}
            },
            8=>for r in exact_vector::lower::lower_plan(plan,None).1 {
                put(&mut data,r.site);
                put(&mut data,r.binding.map_or(NONE,|v|v.0));
                string(&mut data,Some(&r.what));
                string(&mut data,Some(&r.fix));
            },
            9=>for (site,name) in s::style_refusals_for_product(plan,a,second){
                put(&mut data,site); string(&mut data,Some(name));
            },
            10=>data.extend([cl::plan_uses_native_views(plan),b::native_views::local::has_calls(plan)].map(u8::from)),
            11=>error(&mut data,b::native_views::select(plan,app,false,false).err()),
            12=>data.extend([s::select_control(plan,a,false),s::slider(plan,a,false),
                s::switch_control(plan,a,false),s::date_picker(plan,a,false)].map(u8::from)),
            13=>data.extend([s::native(plan,"Svg"),s::native(plan,"Image"),s::native(plan,"Head"),
                s::landmarks(plan),s::colour_scopes(plan),cl::plan_uses_set_scheme(plan),
                s::native_hints(plan),
                s::alerts(plan),cl::dialog_commands_required(plan),s::visual_effects(plan),s::snap(plan),
                s::navigation_chrome(plan),s::hrefs(plan),cl::plan_uses_material(plan),cl::plan_uses_box_shadow(plan),
                s::uses_box_transforms(plan),cl::plan_uses_scroll_edge(plan),cl::plan_uses_press_feedback(plan),
                cl::plan_uses_animations(plan),cl::plan_uses_video(plan),cl::plan_uses_native_views(plan),
                cl::plan_uses_refresh(plan),s::viewport(plan)].map(u8::from)),
            14=>error(&mut data,cl::emit_uikit(plan,a,second,flags&4!=0,flags&8!=0).err()),
            15=>data.extend([exact_apple_stamp::vectors::needed(plan),cl::plan_uses_material(plan),
                cl::plan_uses_select(plan),s::native(plan,"Range"),s::native(plan,"Switch"),
                s::native(plan,"Time"),s::native(plan,"Date"),cl::plan_uses_video(plan)].map(u8::from)),
            _=>panic!("unknown request {op}")
        }
        put(&mut self.log,op*256+flags);
        bytes(&mut self.log,&data);
        data
    }
}
