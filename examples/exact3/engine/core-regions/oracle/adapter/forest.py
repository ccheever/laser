"""Route plan queries to K with dense arm and declaration tables."""
def wire(template,replace):
    from pathlib import Path
    replace(template, "        let mut initializers = vec!", "        Ok(Forest {", """
        let (initializers,stateful) = Initializers::compile(p,lower)?;
        let calls = components::lower_calls(p, lower, &self.scopes)?;
""")
    code=template.read_text().replace("initializers: Vec<Vec<(SlotsId, Body)>>","initializers: Initializers")
    code=code.replace("self.initializers[a as usize]", "self.initializers.arm(a as usize)")
    template.write_text(code+"\n"+Path("oracle/adapter/programs.rs").read_text())
    replace(template, "        if p.regions.iter().enumerate().any", "        let sites = tree.descendants", """
        for (i,r) in p.regions.iter().enumerate(){
            let kind=match r.kind{RegionKind::When=>0,RegionKind::Match=>1,RegionKind::Each=>2};
            if !regions_k::ffi::cr_shape(skip_regions[i],kind,r.arms.len).unwrap(){
                return Err("regions.arm-shape")
            }
        }
""")
    replace(template, "                // A settled slot", "                Ok(Region {", """
                let held=regions_k::ffi::cr_held(p.code(r.subject),&unsettled).unwrap();
""")
    code=template.read_text().replace("    fill_callers: Vec<bool>,","    fill_callers: Vec<u8>,")
    code=code.replace("        let regions = p\n            .regions\n            .iter()\n            .map(|r| {",
        "        let unsettled:Vec<_>=p.derives.iter().map(|d|u8::from(d.unsettled)).collect();\n        let regions=p.regions.iter().map(|r| {")
    code=code.replace("RegionsId(i as u32)",'RegionsId(u32::try_from(i).expect("region exceeds K capacity"))')
    code=code.replace("SlotsId(i as u32)",'SlotsId(u32::try_from(i).map_err(|_| "regions.slot-count")?)')
    template.write_text(code)
    replace(template, "fn fill_callers(", "    pub fn render(", """
fn fill_callers(p:&Plan,scopes:&[ComponentScope])->Vec<u8>{
    let index=|a:Option<exact_plan::ArmsId>|a.map_or(u32::MAX,|id|id.0);
    let parents:Vec<_>=p.arms.iter().map(|a|index(p.region(a.region).arm)).collect();
    let uses:Vec<_>=p.component_uses.iter().zip(scopes).flat_map(|(u,s)|[index(u.arm),index(s.slot_arm)]).collect();
    let mut marked=vec![0;parents.len()];
    let n=regions_k::ffi::cr_fill_callers(&parents,&uses,&mut marked).unwrap();
    assert_ne!(n,u32::MAX);
    marked.truncate(n as usize);
    marked
}

impl Forest {
    fn scoped(&self, arm:usize)->bool{
        regions_k::ffi::cr_keep_scope(self.stateful,&self.fill_callers,u32::try_from(arm).expect("arm exceeds K capacity")).unwrap()
    }
""")
    replace(template,"        match self.tree.children(group)","    /// The occurrences of the root", """
        let rows=self.tree.children(group);
        let id=match rows.first(){Some((_,Site::Branch(i)))=>*i,_=>u32::MAX};
        let keyed=self.regions.get(id as usize).is_some_and(|r|r.key.is_some());
        let branch=regions_k::ffi::cr_sole(crate::count32(rows.len()).ok()?,id,keyed).unwrap();
        (branch!=u32::MAX).then_some(branch)
    }
""")
    replace(template,"        if self.stateful || !self.tree.children(Group::Node(declaration))", "        let fields = self.nodes.fields(declaration)?;", """
        let children=!self.tree.children(Group::Node(declaration)).is_empty();
        let mut group=Group::Arm(p.regions.get(region as usize)?.arms.iter().next()?.0);
        let mut branch_regions=Vec::new();
        loop{
            let kids=self.tree.children(group);
            let (kind,id)=match kids.first()?.1{
                Site::Node(i)=>(0,i),Site::Branch(i)=>(1,i),_=>(2,0)
            };
            let r=p.regions.get(id as usize).filter(|_|kind==1);
            let when=r.is_some_and(|r|r.kind==RegionKind::When);
            let external=r.is_some_and(|r|code_reads_external(p.code(r.subject)));
            match regions_k::ffi::cr_leaf_step(self.stateful,children,crate::count32(kids.len()).ok()?,kind,id,declaration,when,external).unwrap(){
                1=>break,
                2=>{
                    let arm=r?.arms.iter().find(|a|self.arm_contains_node(p,Group::Arm(a.0),declaration))?;
                    group=Group::Arm(arm.0);
                    branch_regions.push(id);
                }
                _=>return None
            }
        }
""")
    replace(template, "            if is_literal_code(p.code(p.binding(*bid).expr))", "        Some(LeafBindingPlan", """
            match regions_k::ffi::cr_leaf_field(is_literal_code(p.code(p.binding(*bid).expr)),matches!(field,Field::HostStyle(_))).unwrap(){
                1=>(),2=>dynamic_indices.push(idx),_=>return None
            }
        }
""")
    replace(template, "    fn arm_contains_node(", "    /// One occurrence of the keyed region", """
    fn arm_contains_node(&self,p:&Plan,group:Group,target:u32)->bool{
        let Group::Arm(root)=group else{return false};
        use regions_k::ffi::{CrSearch,cr_search};
        let mut stack=vec![CrSearch{arm:root,..Default::default()}];
        while let Some(top)=stack.last_mut() {
            let site=self.tree.children(Group::Arm(top.arm)).get(top.site as usize);
            let (kind,id,first,count)=match site.map(|(_,site)|site) {
                Some(Site::Node(id))=>(0,*id,0,0),
                Some(Site::Branch(id))=>p.regions.get(*id as usize)
                    .map_or((2,0,0,0),|r|(1,*id,r.arms.start,r.arms.len)),
                Some(_)=>(2,0,0,0),
                None=>(3,0,0,0),
            };
            let mut child=CrSearch::default();
            match cr_search(top,&mut child,kind,id,first,count,target).unwrap() {
                0=>{stack.pop();}
                1=>return true,
                2=>(),
                3=>stack.push(child),
                4=>return false,
                _=>unreachable!(),
            }
        }
        false
    }
""")
    code=template.read_text().replace("if *e == expr {","if regions_k::ffi::cr_binding(false,true,e.offset,e.len,expr.offset,expr.len).unwrap()==1 {")
    code=code.replace("let value = if !field.unsets_on_refusal()\n                                    && last_expr.as_ref().is_some_and(|(e, _)| *e == expr)", """let prior=last_expr.as_ref().map(|(e,_)|*e).unwrap_or_default();
                                let op=regions_k::ffi::cr_binding(field.unsets_on_refusal(),last_expr.is_some(),prior.offset,prior.len,expr.offset,expr.len).unwrap();
                                let value = if op==1""").replace("} else if field.unsets_on_refusal() {","} else if op==2 {")
    template.write_text(code)
