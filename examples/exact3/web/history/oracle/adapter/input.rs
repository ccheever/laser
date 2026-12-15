// Flat boundary format. Strings are pairs of byte offset and length.
// These views are borrowed from the existing plan for one synchronous call.
#[derive(Default)]
pub(crate) struct Input {
    pub m: Vec<u32>,
    pub data: Vec<u8>,
}
impl Input {
    pub fn new(m: &[u32]) -> Self {
        Self { m:m.to_vec(), data:Vec::new() }
    }
    pub fn text(&mut self,s:&str) {
        self.m.extend([u32::try_from(self.data.len()).unwrap(),u32::try_from(s.len()).unwrap()]);
        self.data.extend(s.as_bytes());
    }
    pub fn code(&mut self,plan:&crate::plan::Plan,ops:&[exact_plan::bytecode::Instruction]) {
        for i in ops {
            let fields = if i.op==exact_plan::Opcode::Record {
                plan.type_(exact_plan::TypesId(i.args[0] as u32)).fields.len
            } else {0};
            self.m.extend([i.pc as u32,i.op as u32,i.args[0] as u32,i.args[1] as u32,i.args[2] as u32,fields]);
        }
    }
}
impl Input {
    pub fn keep(plan:&crate::plan::Plan,census:&crate::census::Census)->Self {
        let flags=census.embed.is_some() as u32 | ((census.fragment.is_some() as u32)<<1)
            | ((crate::admission::auth::declared(plan) as u32)<<2) | ((plan.facts.cold_region.is_some() as u32)<<3);
        let mut input=Self::new(&[flags,plan.resources.len() as u32]);
        for r in &plan.resources {
            let row=r.keep as u32 | ((r.transient as u32)<<1) | ((r.placeholder.is_some() as u32)<<2)
                | ((!r.each.is_empty() as u32)<<3) | ((crate::resource::sources::platform(plan,r) as u32)<<4)
                | ((crate::world::resource(plan,r) as u32)<<5) | ((crate::app_data::esm::resource(plan,r) as u32)<<6);
            input.m.push(row);
            input.text(plan.str(r.source));
        }
        for f in &plan.fetches {
            input.text(plan.str(plan.sources[f.source.0 as usize].name));
            let parts:Vec<_>=plan.fetch_parts(f.headers).collect();
            input.m.push(parts.len() as u32);
            for (k,v) in parts {input.text(k); input.text(v);}
        }
        input
    }
}
impl Input {
    pub fn routes(plan:&crate::plan::Plan, app_id:Option<&str>)->Self {
        let mut input=Input::new(&[plan.routes.len() as u32]);
        input.text(app_id.unwrap_or_default());
        for row in &plan.routes {
            input.text(plan.str(row.name));
            input.text(plan.str(row.pattern));
            input.m.push(row.parent.map_or(u32::MAX,|p|p.0));
        }
        input
    }
    pub fn targets(&mut self,plan:&crate::plan::Plan) {
        for b in plan.bindings.iter() {
            if b.kind==exact_plan::BindingKind::Prop && b.id==exact_kernel_style::PropId::Target as u16 {
                if let Some(s)=crate::routes::split::literal_value(plan,b.expr) {self.text(s);}
            }
        }
    }
    pub fn window(plan:&crate::plan::Plan,app_id:Option<&str>,origin:Option<&str>)->Self {
        let mut input=Self::routes(plan,app_id);
        input.m.extend([plan.router.is_some() as u32,crate::commands::selected(plan).open_window as u32,
            (!plan.route_guards.is_empty()) as u32]);
        input.text(origin.unwrap_or_default());
        input.m.extend([plan.route_windows.len() as u32,plan.route_params.len() as u32]);
        for row in &plan.route_windows { input.m.extend([row.route.0,row.policy]); }
        for row in &plan.route_params {
            input.m.extend([row.route.0,row.is_query as u32,row.identity as u32]);
            input.text(plan.str(row.name));input.text(plan.str(row.default_value));
        }
        input.targets(plan);
        input
    }
    pub fn selector(plan:&crate::plan::Plan,kinds:&[usize],literal:bool)->Self {
        let mut args=Self::new(&[plan.nodes.len() as u32,literal as u32]);
        for &id in kinds {
            args.m.extend([id as u32,crate::projection::props::has_prop(plan,id,exact_kernel_style::PropId::Markup) as u32]);
        }
        args
    }
}
impl Input {
    pub fn split(plan:&crate::plan::Plan,development:bool,controls:bool,embed:bool,app:Option<&str>)->Self {
        use crate::routes::split;
        let mut a=Self::routes(plan,app);
        let modal=(0..plan.nodes.len()).any(|i|split::modal(plan,i)) || plan.routes.iter().any(|r|r.presentation!=exact_plan::RoutePresentation::Push);
        let inert=plan.bindings.iter().any(|b|b.kind==exact_plan::BindingKind::Prop && b.id==exact_kernel_style::PropId::Inert as u16);
        a.m.extend([split::selected(plan) as u32,development as u32,controls as u32,embed as u32,modal as u32,
                    crate::bindings::scoped(plan) as u32,inert as u32,(!crate::route_scroll::scroll_kinds(plan).is_empty()) as u32]);
        for row in &plan.route_splits {a.m.extend([row.route.0,row.width,row.min_width,row.min_pane,row.max_pane]);}
        a
    }
}
impl Input {
    pub fn persisted(plan:&crate::plan::Plan,census:&crate::census::Census,reached:&[u32])->Self {
        let mut args=Input::new(&[census.embed.is_some() as u32 | ((census.fragment.is_some() as u32)<<1) |
            ((plan.facts.cold_region.is_some() as u32)<<2),plan.slots.len() as u32]);
        args.m.extend(plan.slots.iter().map(|s|s.persist as u32|((s.owner.is_some() as u32)<<1)));
        args.m.extend(reached);
        args
    }
    pub fn persist(plan:&crate::plan::Plan,persisted:&[(usize,u32)],settings:Option<&crate::web_persist::Settings>)->Self {
        let mut input=Self::default();
        input.text(&crate::web_keep::plan_digest12(plan));
        let (name,version)=settings.map(|s|s.history_header()).unwrap_or(("",0));
        input.text(name);
        input.m.extend([version,0]);
        for &(i,id) in persisted {
            let slot=plan.slot(exact_plan::SlotsId(id));
            input.m.push(i as u32);
            input.text(plan.str(slot.name));
            let ty=plan.type_(slot.ty);
            let elem=ty.elem.map(|id|plan.type_(id));
            let scalar=elem.as_ref().unwrap_or(&ty);
            input.m.extend([ty.kind as u32,elem.as_ref().map_or(u32::MAX,|row|row.kind as u32),
                plan.list_maximum(slot.ty).map_or(0,|n|n.get()),scalar.fields.len]);
            for field in scalar.fields.iter(){input.text(plan.str(plan.field(field).name));}
        }
        input.m[5]=input.m.len() as u32;
        if let Some(settings)=settings {settings.history_rows(&mut input);}
        input
    }
}
impl Input {
    fn body(&mut self,plan:&crate::plan::Plan,body:exact_plan::Code,field:usize) {
        self.m[field]=self.m.len().try_into().unwrap();
        let count=self.m.len();
        self.m.push(0);
        for instruction in exact_plan::bytecode::instructions(plan.code(body)) {
            self.m[count]+=1;
            match instruction {
                Ok(i)=>{
                    self.code(plan,&[i]);
                    if i.op==exact_plan::Opcode::Str {
                        let text=plan.str(exact_plan::StrId(i.args[0] as u32));
                        let row=self.m.len()-3;
                        self.m[row]=self.data.len() as u32;
                        self.m[row+1]=text.len() as u32;
                        self.data.extend(text.as_bytes());
                    }
                }
                Err(_)=>self.m.extend([0,61,0,0,0,0]),
            }
        }
    }
    pub fn fragments(plan:&crate::plan::Plan,code:exact_plan::Code)->Self {
        let mut input=Input::new(&[0,plan.slots.len() as u32,plan.derives.len() as u32,plan.actions.len() as u32]);
        let derives=4+plan.slots.len()*2;
        let actions=derives+plan.derives.len();
        input.m.resize(actions+plan.actions.len(),0);
        input.m.extend([plan.router.map_or(u32::MAX,|id|id.0),plan.mutations.len() as u32]);
        input.m.extend(plan.mutations.iter().map(|r|r.slot.0));
        for action in &plan.actions {
            let ids=crate::active::access(plan,action.body,exact_plan::Opcode::StoreSlot);
            input.m.push(ids.len() as u32);
            input.m.extend(ids);
        }
        input.body(plan,code,0);
        for (i,slot) in plan.slots.iter().enumerate(){
            input.m[5+i*2]=slot.persist as u32;
            input.body(plan,slot.init,4+i*2);
        }
        for (i,row) in plan.derives.iter().enumerate(){input.body(plan,row.body,derives+i);}
        for (i,row) in plan.actions.iter().enumerate(){input.body(plan,row.body,actions+i);}
        input
    }
}
// Borrow finite role values and admitted DOM events from projection.
// The parent graph preserves arm hops when the node has no direct parent.
impl Input {
    pub fn tab(plan:&crate::plan::Plan)->Self {
        use crate::{expr,plan::Plan,projection::props};
        use exact_kernel_style::PropId;
        use exact_plan::{RegionKind,Value};
        let mut guarded=Plan::new(plan);
        let mut arms=plan.facts.route_arms.clone().unwrap_or_default();
        for (id,region) in plan.regions.iter().enumerate() {
            if region.kind==RegionKind::When && !arms.contains_key(&(id as u32)) {
                let scope=props::site_scope(&guarded,region.parent,region.arm);
                if let Some(Value::Bool(yes))=expr::constant(&guarded,region.subject,&scope) {
                    arms.insert(id as u32,usize::from(!yes));
                }
            }
        }
        guarded.facts.route_arms=(!arms.is_empty()).then_some(arms);
        let parent=|n:Option<exact_plan::NodesId>,a:Option<exact_plan::ArmsId>| {
            n.map(|n|n.0+1).or_else(||a.map(|a|plan.nodes.len() as u32+a.0+1)).unwrap_or(0)
        };
        let mut input=Self::default();
        for (id,node) in plan.nodes.iter().enumerate() {
            let at=input.m.len();
            input.m.extend([parent(node.parent,node.arm),0,0]);
            if let Some(binding)=props::binding(plan,id,PropId::AccessibilityRole) {
                if crate::regions::included(&guarded,node.parent,node.arm) {
                    let mut scope=props::site_scope(&guarded,node.parent,node.arm);
                    scope.finite_items=true;
                    let _=expr::finite(&guarded,binding.expr,&scope,&mut |v|{
                        if let Some(label)=v.as_str(){input.m[at+1]+=1; input.text(label);}
                        Ok(String::new())
                    });
                    for h in node.handlers.iter(){
                        if let Ok(row)=crate::active::events::admit(plan.handler(h).event) {
                            input.m[at+2]+=1;
                            input.text(row.dom);
                        }
                    }
                }
            }
        }
        for arm in &plan.arms {
            let r=plan.region(arm.region);
            input.m.extend([parent(r.parent,r.arm),0,0]);
        }
        input
    }
}
impl Input {
    pub fn style(plan:&crate::plan::Plan, embed:bool)->Self {
        use crate::routes::split;
        let mut a=Self::routes(plan,None);
        a.m.extend([split::selected(plan) as u32,embed as u32,plan.facts.container_units.get() as u32,plan.route_splits.len() as u32]);
        for row in &plan.route_splits {a.m.extend([row.route.0,row.width,row.min_width,row.min_pane,row.max_pane]);}
        if plan.route_splits.is_empty(){
            for bits in (0..plan.nodes.len()).filter_map(|i|split::width(plan,i)).map(f64::to_bits) {
                a.m.extend([bits as u32,(bits>>32) as u32]);
            }
        }
        a
    }
}
impl Input {
    pub fn split_site(plan:&crate::plan::Plan,site:usize)->Self{
        use crate::projection::props;
        use exact_kernel_style::PropId::*;
        let mut input=Self::new(&[props::has_prop(plan,site,NavigationKey) as u32,
            props::has_prop(plan,site,NavigationBack) as u32,props::has_prop(plan,site,NavigationPresentation) as u32]);
        for prop in [NavigationSplit,NavigationPresentation] {
            input.text(props::binding(plan,site,prop).and_then(|b|crate::routes::split::literal_value(plan,b.expr)).unwrap_or_default());
        }
        input
    }
}
impl Input {
    pub fn depths(plan:&crate::plan::Plan,slots:&crate::routes::InstanceSlots<'_>,enabled:bool)->Self {
        let mut a=Self::new(&[plan.arms.len() as u32,enabled as u32]);
        for (i,arm) in plan.arms.iter().enumerate(){
            let region=plan.region(arm.region);
            let frame=plan.component_def_frames.iter().any(|df|plan.component_def(df.def).arm.0 as usize==i);
            a.m.extend([region.arm.map_or(0,|a|a.0+1),(region.kind==exact_plan::RegionKind::Each) as u32,frame as u32]);
        }
        for (i,&id) in crate::resource::slots(plan).iter().enumerate(){
            a.m.extend([plan.slots[id as usize].owner.map_or(0,|a|a.0+1),slots.kept_depth(i).map_or(0,|n|n as u32+1)]);
        }
        a
    }
}
