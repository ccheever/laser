from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
projections=("bodies","geometry","mesh","convex")
extra=("key_change","key_seek","key_get","classify_rows","accepted","prepare_proxy","probe_endpoint","update_bound","saved_refresh","saved_scan","select_rows","live_proxy","input_value","unchanged","wake_support","retain_support","repair_set","sort_holds","retire_proxy","install_proxy","collect_dirty","unchanged_ancestor","changed_joints","joint_owed","joint_known","joint_live","cold_candidate","cold_reset","neighbors","copy_ids","filter_ids","filter_holds","unchanged_target","expand","owner","family","add_child","drop_child","movers","incidence","slots","held","candidate","cold_bound","material","rolling")
faults=("remove","update","query","overlapping","predict","resting_bound","endpoint_bound","allows")+extra
def install(src,skip=False):
    spec=spec_from_file_location("bodies_project","bodies/oracle/project.py")
    bodies=module_from_spec(spec)
    spec.loader.exec_module(bodies)
    bodies.install(src)
    body=src/"body.rs"
    body.write_text(body.read_text().replace("    fn loan(","    pub(super) fn loan("))
    tree=src/"tree.rs"
    s=tree.read_text()
    tests=s[s.index('#[cfg(test)]\n#[path = "../tests/unit/overlaps.rs"]'):]
    adapter=Path(__file__).with_name("adapter")
    code=(adapter/"tree.rs").read_text()
    proxy=(adapter/"proxy.rs").read_text()
    if skip:
        responses={"predict":"Err(StepError::Invalid(\"nonfinite scalar\"))","allows":"false",
                   "resting_bound":"self.bound","endpoint_bound":"self.bound"}
        for name in faults:
            if name in extra: continue
            snippet='if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+responses.get(name,"")+';}'
            if name in responses:
                at=proxy.index("{",proxy.index("fn "+name+"("))+1
                proxy=proxy[:at]+snippet+proxy[at:]
            else:
                at=code.index("{",code.index("pub fn "+name+"("))+1
                code=code[:at]+snippet+code[at:]
    tree.write_text(code+"\n"+tests)
    endpoint="""
pub(super) fn probe_endpoint(proxy:&Proxy)->bool{
    kp::p3_endpoint_moves(&proxy.body.loan(),
        &geometry::k_frame(&proxy.parts),&geometry::k_frame(&proxy.placed),
        geometry::k_store(&proxy.parts),proxy.collider.is_some()).unwrap()
}
"""
    if skip:
        endpoint=endpoint.replace("    kp::p3_endpoint_moves", '    if std::env::var("P3_FAULT").as_deref()==Ok("probe_endpoint"){return false;}\n    kp::p3_endpoint_moves')
    phase=src/"broadphase.rs"
    s=phase.read_text()
    start=s.index("pub(crate) fn minv")
    record=s.index("#[derive(Clone)]",start)
    functions=s.index("    pub fn allows(",record)
    read=s.index("    fn read(",functions)
    start_material=s.index("        valid(",s.index("        let material = read::<Material>",read))
    end_rolling=s.index("        let mut parts = Geometry::read(",start_material)
    material="kp::p3_proxy_material(material.friction,material.restitution).unwrap()"
    arm="kp::p3_proxy_rolling(collider.is_some(),rolling).unwrap()"
    if skip:
        material='if std::env::var("P3_FAULT").as_deref()==Ok("material"){0}else{'+material+'}'
        arm='if std::env::var("P3_FAULT").as_deref()==Ok("rolling"){0}else{'+arm+'}'
    s=s[:start_material]+f"""
        proxy_status({material})?;
        let rolling=if rolling {{read::<RollingResistance>(w,e).arm}} else {{0.}};
        proxy_status({arm})?;
"""+s[end_rolling:]
    geometry=src/"geometry/mod.rs"
    geometry.write_text(geometry.read_text()+"\npub(super) fn publish_proxy_frame(g:&mut Geometry,f:kg::P3ConvexFrame){publish(g,f)}\n")
    prepare=(adapter/"prepare.rs").read_text()
    if skip:
        at=prepare.index("{")+1
        prepare=prepare[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("prepare_proxy"){return Ok((0.,parts.clone()));}'+prepare[at:]
    begin=s.index("        let centre = vec3(body.mass.local_centre);",read)
    end=s.index("        let mut proxy = Self",begin)
    s=s[:begin]+"        let (core_reach,placed)=prepare_proxy(&mut body,&mut parts,root!=e,relative,c)?;\n"+s[end:]
    moves=s.index("        if let Some(target) = body",read)
    post=s.index("#[derive(Clone, Default)]",moves)
    s=s[:start]+proxy+s[record:functions]+s[read:moves]+"""
        proxy.body.endpoint_moves=kp::p3_endpoint_moves(&body.loan(),
            &geometry::k_frame(&proxy.parts),&geometry::k_frame(&proxy.placed),
            geometry::k_store(&proxy.parts),collider.is_some()).unwrap();
        Ok(proxy)
    }
}
"""+s[post:]
    neighbors=(adapter/"neighbors.rs").read_text()
    if skip:
        at=neighbors.index("{",neighbors.index("pub fn neighbors("))+1
        neighbors=neighbors[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("neighbors"){return;}'+neighbors[at:]
    a=s.index("    pub fn candidate(")
    b=s.index("    /// The bound the cold walk",a)
    s=s[:a]+neighbors+s[b:]
    step=src/"step.rs"
    caller=step.read_text()
    for before,after in [
        ("d.neighbors(id, |j| j > id,", "d.neighbors(id, 1, |_| false,"),
        ("d.neighbors(id, |_| true,", "d.neighbors(id, 0, |_| false,"),
        ("d.neighbors(id, include,", "d.neighbors(id, 2, |j| marked(&b.visiting,j),"),
    ]:
        assert caller.count(before)==1,before
        caller=caller.replace(before,after)
    step.write_text(caller)
    a=s.index("    pub fn held(")
    b=s.index("    pub fn update_bound(",a)
    s=s[:a]+"""
    pub fn held(&self,b:&Body)->bool{
        #[cfg(test)]
        let wake=self.wake_holds;
        #[cfg(not(test))]
        let wake=false;
        kp::p3_target_held(&b.loan(),&self.target_only,wake).unwrap()
    }
"""+s[b:]
    a=s.index("    pub fn update_bound(")
    b=s.index("    pub fn candidate(",a)
    change=(adapter/"change.rs").read_text()
    if skip:
        at=change.index("{")+1
        change=change[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("update_bound"){return Ok(());}'+change[at:]
    s=s[:a]+change+s[b:]
    a=s.index("    pub fn cold_bound(")
    b=s.index("    /// The cursor's low",a)
    s=s[:a]+"""
    pub fn cold_bound(&self,p:&Proxy)->Aabb{
        from_box(kp::p3_cold_bound(&p.body.loan(),&to_box(p.bound),&geometry::k_frame(&p.placed),
            geometry::k_store(&p.placed),p.collider.is_some(),self.settings.map_or(0.,|s|s.0.slop)).unwrap())
    }
"""+s[b:]
    if skip:
        for name,reply in [("held","false"),("candidate","None"),("cold_bound","p.bound")]:
            at=s.index("{",s.index("pub fn "+name+"("))+1
            s=s[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+reply+';}'+s[at:]
    slots=(adapter/"slots.rs").read_text()
    if skip:
        at=slots.index("{")+1
        slots=slots[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("slots"){return (vec![],0);}' +slots[at:]
    a=s.index("    pub fn ids(")
    s=s[:a]+slots+s[s.index("    pub fn children(",a):]
    a=s.index("            let required = self",s.index("        if self.slots.len() > l.max_entity_slots"))
    s=s[:a]+"            let required = self.slot_snapshot(l.max_entity_slots).1;\n"+s[s.index('            capacity("max_entity_slots"',a):]
    incidence=(adapter/"incident.rs").read_text()
    if skip:
        at=incidence.index("{")+1
        incidence=incidence[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("incidence"){return;}' +incidence[at:]
    a=s.index("    pub fn incidence(")
    s=s[:a]+incidence+s[s.index("\n}",a):]
    family=(adapter/"family.rs").read_text()
    if skip:
        at=family.index("{")+1
        family=family[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok(if add{"add_child"}else{"drop_child"}){return;}'+family[at:]
        at=family.index("result.truncate(n")
        family=family[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("family"){return Vec::new().into_iter();}'+family[at:]
        at=family.index("{",family.index("fn retain_movers"))+1
        family=family[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("movers"){return;}'+family[at:]
    s=s[:s.index("    pub fn children(")]+family+s[s.index("    fn owner("):]
    s=s.replace("self.movers.retain(|i| old.binary_search(i).is_err());","self.retain_movers(old);")
    s=s.replace("self.children[p.body.id.index as usize].retain(|&k| k != id)","self.change_child(p.body.id.index,id,false)")
    a=s.index("                let r = root.index as usize;")
    b=s.index("                self.children[r].push(id);",a)+len("                self.children[r].push(id);")
    s=s[:a]+"                self.change_child(root.index,id,true);"+s[b:]
    owner=(adapter/"path.rs").read_text()
    if skip:
        at=owner.index("{")+1
        owner=owner[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("owner"){return Ok(None);}'+owner[at:]
    a=s.index("    fn owner(")
    s=s[:a]+owner+s[s.index("    /// Whether the row of column",a):]
    expand=(adapter/"expand.rs").read_text()
    if skip:
        at=expand.index("{")+1
        expand=expand[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("expand"){return Ok(());}'+expand[at:]
    a=s.index("    pub(crate) fn expand(")
    s=s[:a]+expand+s[s.index("    pub fn refresh(",a):]
    refresh=(adapter/"refresh.rs").read_text()
    if skip:
        for name,reply in [('copy_ids',''),('filter_ids',''),('filter_holds',''),('unchanged_target','false')]:
            at=refresh.index("{",refresh.index("fn "+name+"("))+1
            refresh=refresh[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+reply+';}'+refresh[at:]
    s=s.replace("    pub fn accepted(",refresh+"    pub fn accepted(")
    for before,after in [
        ('old.clone_from(&self.retry);','Self::copy_ids(old,&self.retry,false);'),
        ('targets.clone_from(&self.retry_targets);','Self::copy_ids(targets,&self.retry_targets,false);'),
        ('self.retry.clone_from(old);','Self::copy_ids(&mut self.retry,old,false);'),
        ('self.retry_targets.clone_from(&targets);','Self::copy_ids(&mut self.retry_targets,&targets,false);'),
        ('self.reread.clone_from(old);','Self::copy_ids(&mut self.reread,old,false);'),
        ('self.reread.clear();','Self::copy_ids(&mut self.reread,&[],true);'),
        ('self.retry.clear();','Self::copy_ids(&mut self.retry,&[],true);'),
        ('self.retry_targets.clear();','Self::copy_ids(&mut self.retry_targets,&[],true);'),
        ('targets.retain(|id| old.binary_search(id).is_err());','Self::filter_ids(targets,old);'),
        ('self.target_only.retain(|id| old.binary_search(id).is_err());','Self::filter_ids(&mut self.target_only,old);'),
        ('self.holds.retain(|e| old.binary_search(&e.index).is_err());','Self::filter_holds(&mut self.holds,old,false);'),
    ]:
        assert before in s,before
        s=s.replace(before,after)
    a=s.index('        self.holds\n            .retain(')
    b=s.index('        if !rebuild {',a)
    s=s[:a]+'        Self::filter_holds(&mut self.holds,&self.target_only,rebuild);\n'+s[b:]
    a=s.index('                let held = self.get(id).filter(')
    b=s.index('                if let Some(p) = held {',a)
    s=s[:a]+'                let held=self.get(id).filter(|p|self.unchanged_target(w,p,repair,refresh_shapes));\n'+s[b:]
    cold=(adapter/"cold.rs").read_text()
    if skip:
        for name,reply in [("cold_candidate","None"),("reset","")]:
            at=cold.index("{",cold.index("pub fn "+name+"("))+1
            label="cold_reset" if name=="reset" else name
            cold=cold[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+reply+';}'+cold[at:]
    a=s.index("    /// The cursor's low")
    b=s.index("    pub fn incident(",a)
    s=s[:a]+s[b:]+"\n"+cold
    caller=step.read_text()
    assert caller.count("cold_neighbors: ColdNeighbors,")==1
    step.write_text(caller.replace("cold_neighbors: ColdNeighbors,", "cold_neighbors: KColdNeighbors,"))
    joints=(adapter/"joints.rs").read_text()
    if skip:
        at=joints.index("{",joints.index("fn joint_update("))+1
        joints=joints[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok(if known{"joint_known"}else{"joint_live"}){return Ok(());}'+joints[at:]
    before="joints.apply(&mut self.known, |_, _, _| Ok(()))?;"
    assert s.count(before)==1
    s=s.replace(before,"joint_update(&joints,&mut self.known,true,l.max_entity_slots,|_,_,_,_|{})?;")
    a=s.index("        let rows: Vec<&Joint3D> = match &joints")
    b=s.index("        if check_retained_incidence {",a)
    s=s[:a]+"""
        let mut list=std::mem::take(&mut self.joints);
        let installed=joint_update(&joints,&mut list,false,l.max_entity_slots,|_,_,add,k|{
            #[cfg(test)]
            {
                self.joint_reads+=1;
                if add && std::mem::take(&mut skip_joint){return;}
            }
            self.incidence(k,add);
        });
        self.joints=list;
        installed?;
"""+s[b:]+"\n"+joints
    marked=(adapter/"marked.rs").read_text()
    if skip:
        for name in ["changed_joints","joint_owed"]:
            at=marked.index("{",marked.index("fn "+name+"("))+1
            marked=marked[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return;}'+marked[at:]
    a=s.index("    /// Whether the joint ")
    b=s.index("    /// The indices a refresh",a)
    s=s[:a]+marked+s[b:]
    before="old.extend(joints.filter(|&id| !self.same_joint(w, &marks, id)));"
    assert s.count(before)==1
    s=s.replace(before,"self.changed_joints(w,&marks,joints,old);")
    a=s.index("            for i in 0..old.len() {",s.index("        if !matches!(read, JointRead::Unread) {"))
    b=s.index("        }\n        sort_unique(old);",a)
    s=s[:a]+"            self.joint_owed(w,&marks,old);\n"+s[b:]
    dirty=(adapter/"dirty.rs").read_text()
    if skip:
        for name,reply in [("collect_dirty",""),("unchanged_ancestor","false")]:
            at=dirty.index("{",dirty.index("fn "+name+"("))+1
            dirty=dirty[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+reply+';}'+dirty[at:]
    a=s.index("    /// Whether `id`, an entity")
    b=s.index("    fn sample_joint(",a)
    s=s[:a]+dirty+s[b:]
    s=s.replace("            walk.extend_from_slice(&old[poses..]);","            let moved=old[poses..].to_vec();")
    a=s.index("            while let Some(id) = walk.pop()")
    b=s.index("        // A joint whose row is edited",a)
    s=s[:a]+"            Self::collect_dirty(w,&marks,walk,&moved,old);\n            walk.clear();\n        }\n"+s[b:]
    a=s.index("        let read = if self.adjacent.len()")
    b=s.index("        if !matches!(read",a)
    s=s[:a]+"""
        #[cfg(test)]
        let seed=self.joint_seed;
        #[cfg(not(test))]
        let seed=false;
        let read=match kp::p3_joint_read_mode(self.adjacent.len() as u64,l.max_entity_slots,
            marks.marked::<Joint3D>(since).next().is_some(),seed).unwrap(){
            0=>JointRead::Unread,
            1=>JointRead::all(w),
            2=>JointRead::marked(w,&marks,since),
            3=>return (JointRead::all(w),Ok(())),
            _=>unreachable!()
        };
"""+s[b:]
    for ids in ["old","targets","&mut self.walk","&mut old"]:
        s=s.replace("sort_unique("+ids+");","Self::sort_indices("+ids+");")
    population=(adapter/"population.rs").read_text()
    if skip:
        for name in ["retire_proxy","install_proxy"]:
            at=population.index("{",population.index("fn "+name+"("))+1
            keep_counts="self.publish_counts(kp::p3_population_change(&self.totals(),true,pack_key(p.id),pack_key(p.body.id),p.collider.is_some(),p.body.rigid.ccd_mode as u32).unwrap());" if name=="install_proxy" else ""
            population=population[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){'+keep_counts+'return;}'+population[at:]
    s=s.replace("    pub fn accepted(",population+"    pub fn accepted(")
    a=s.index("                if p.id == p.body.id {",s.index("            let mut prior_collider = None;"))
    b=s.index("            let e = marks",a)
    s=s[:a]+"""
                self.retire_proxy(&p,id);
                prior_collider=p.collider.map(|_|p.id);
            }
"""+s[b:]
    a=s.index('            capacity(\n                "max_entity_slots",',a)
    b=s.index("            if i >= self.slots.len()",a)
    s=s[:a]+"""
            let limit=l.max_entity_slots;
            let required=kp::p3_proxy_required(id,root.index,limit).unwrap();
            if required!=0{return Err(StepError::Capacity{field:"max_entity_slots",required,limit:limit as u64});}
            let mut p=Proxy::read(w,e,root,local,c,rolling)?;
            self.install_proxy(w,&mut p,prior_collider,repair,rebuild,c.slop);
"""+s[b:]
    a=s.index("        old.retain(|&id| {",s.index("        self.retain_movers(old);"))
    b=s.index("        #[cfg(test)]",a)
    s=s[:a]+"""
        old.retain(|&id|{
            let e=marks.entity(id);
            kp::p3_proxy_reread(self.get(id).is_some(),self.incident(id).next().is_some(),
                e.is_some_and(|k|w.has::<RigidBody3D>(k)),e.is_some_and(|k|w.has::<Collider>(k))).unwrap()
        });
"""+s[b:]
    s=s.replace("p.body.wake |= wake && p.body.saved.flags & FLAG_ASLEEP != 0;",
                "p.body.wake=kp::p3_proxy_wake(p.body.wake,wake,p.body.saved.flags as u32).unwrap();")
    repair=(adapter/"repair.rs").read_text()
    if skip:
        for name,reply in [("repair_set","false"),("sort_holds","")]:
            at=repair.index("{",repair.index("fn "+name+"("))+1
            repair=repair[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+reply+';}'+repair[at:]
    s=s.replace("    pub fn accepted(",repair+"    pub fn accepted(")
    a=s.index("        let shape_digest = engine::resource_digest::<Shapes3D>")
    b=s.index("        Self::filter_ids(&mut self.target_only,old);",a)
    s=s[:a]+"        let refresh_shapes=self.repair_set(w,key,old,repair);\n"+s[b:]
    assert "sort_unique(&mut self.holds);" in s
    s=s.replace("sort_unique(&mut self.holds);","self.sort_holds();")
    support=(adapter/"support.rs").read_text()
    if skip:
        for name in ["wake_support","retain_support"]:
            at=support.index("{",support.index("fn "+name+"("))+1
            support=support[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return;}'+support[at:]
    s=s.replace("    pub fn accepted(",support+"    pub fn accepted(")
    a=s.index("        // Wake the whole support")
    b=s.index("        if self.slots.len() > l.max_entity_slots",a)
    s=s[:a]+"""
        self.wake_support();
        self.sort_holds();
        self.retain_support(old,repair,rebuild);
"""+s[b:]
    s+="\n"+(adapter/"indexed.rs").read_text()
    indexed="""
    pub(super) fn input_value<T:BroadInput>(p:&Proxy,now:Option<T>)->bool{
        let current=now.map(T::cells).unwrap_or_default();
        let prior=T::stored(p).map(T::cells).unwrap_or_default();
        kp::p3_input_same(joint_key(p.id),joint_key(p.body.id),T::KIND,&current,&prior,&body::kp(p.body.pose)).unwrap()
    }
    pub(super) fn unchanged<T:BroadInput>(&self,w:&World,marks:&engine::Marks<'_>,id:u32)->bool{
        #[cfg(test)]
        let seed=self.unchanged_seed.map_or(0,|b|if b{2}else{1});
        #[cfg(not(test))]
        let seed=0;
        let p=self.get(id);
        let live=marks.entity(id);
        match kp::p3_input_match(self.rows_current,p.is_some(),live.is_some(),
            p.map_or(0,|q|joint_key(q.id)),live.map_or(0,|e|joint_key(EntityKey::from_entity(e))),seed).unwrap(){
            0=>false,
            1=>true,
            2=>Self::input_value(p.unwrap(),w.get::<T>(live.unwrap()).map(|r|*r)),
            _=>unreachable!(),
        }
    }
"""
    if skip:
        for name in ["input_value","unchanged"]:
            at=indexed.index("{",indexed.index("fn "+name+"<"))+1
            indexed=indexed[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return false;}'+indexed[at:]
    a=s.index("    fn unchanged<T:")
    b=s.index("    fn sort_indices(",a)
    s=s[:a]+indexed+s[b:]
    selection=(adapter/"selection.rs").read_text()
    if skip:
        for name,reply in [("select_rows","Ok(())"),("live_proxy","None")]:
            at=selection.index("{",selection.index("fn "+name+"("))+1
            selection=selection[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return '+reply+';}'+selection[at:]
    s=s.replace("    pub fn accepted(",selection+"    pub fn accepted(")
    a=s.index("                Self::copy_ids(old,&self.retry,false);",s.index("    pub fn refresh("))
    b=s.index("            }\n        };",a)
    s=s[:a]+"                (JointRead::all(w), self.select_rows(w,key,false,true,old))\n"+s[b:]
    a=s.index("        match self.since.filter(|_| current)")
    b=s.index("        let mut read = Vec::new();",a)
    s=s[:a]+"        self.select_rows(w,key,current,false,&mut old)?;\n"+s[b:]
    for prefix in ["let Some(e) = ", "let e = "]:
        start=s.index(prefix+"marks\n                .entity(id)",s.index("    pub fn refresh("))+len(prefix)
        end=s.index("w.has::<Collider>(e))",start)+len("w.has::<Collider>(e))")
        s=s[:start]+"Self::live_proxy(w,&marks,id)"+s[end:]
    saved=(adapter/"saved.rs").read_text()
    if skip:
        at=saved.index("{",saved.index("fn refresh("))+1
        saved=saved[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("saved_refresh"){return Ok(());}'+saved[at:]
        at=saved.index("{",saved.index("fn borrow_rows("))+1
        saved=saved[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("saved_scan"){return vec![];}'+saved[at:]
    s=s.replace("SavedPairs<ManifoldMeta3D>","SavedView").replace("SavedPairs::capture","SavedView::capture")+"\n"+saved
    assert "SavedPairs::capture" in step.read_text()
    step.write_text(step.read_text().replace("SavedPairs::capture","SavedView::capture"))
    revision=(adapter/"revision.rs").read_text()
    if skip:
        for name in ["classify_rows","accepted"]:
            at=revision.index("{",revision.index("fn "+name+"("))+1
            revision=revision[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return;}'+revision[at:]
    a=s.index("        if !rebuild {",s.index("joint_update(&joints,&mut self.known"))
    b=s.index("        self.target_only = targets;",a)
    s=s[:a]+"        self.classify_rows(marks.revision(),false,old,&targets);\n"+s[b:]
    a=s.index("    pub fn accepted(")
    b=s.index("    /// A target-only write",a)
    s=s[:a]+revision+s[b:]
    keys=(adapter/"keys.rs").read_text()
    if skip:
        for label,method,result in [("key_change","change",""),("key_seek","lower_bound","None"),("key_get","get","None")]:
            at=keys.index("{",keys.index("fn "+method+"("))+1
            keys=keys[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+result+';}'+keys[at:]
    assert s.count("exact_game_core::PagedMap<EntityKey, ()>")==1
    s=s.replace("exact_game_core::PagedMap<EntityKey, ()>","ColliderKeys")
    step.write_text(step.read_text().replace("let (&key, ()) = d.collider_keys.range(&low).next()?;", "let key = d.collider_keys.lower_bound(low)?;"))
    children=(adapter/"families.rs").read_text()
    if skip:
        # Suppressing a removal can leave an old parent in place.
        # Keep that corrupted row in the bypass probe for comparison.
        children=children.replace("assert_eq!(status,0);",
            'if add && status==1 {assert!(matches!(std::env::var("P3_FAULT").as_deref(),Ok("drop_child"|"retire_proxy")));}else{assert_eq!(status,0);}')
    # The binding returns owned transport. Take one copy per family,
    # preserving the original loop and the per-child write order.
    commit=src/"commit.rs"
    caller=commit.read_text()
    caller=caller.replace('for j in 0..=d.children(e.index).len() {','let family_rows=d.children(e.index);\n            for j in 0..=family_rows.len() {')
    commit.write_text(caller.replace('d.children(e.index)[j - 1]','family_rows[j - 1]'))
    s=s.replace("children: Vec<Vec<u32>>","children: Families")
    s=s.replace("bytes(&self.children)","self.children.held_bytes()").replace("            + self.children.iter().map(bytes).sum::<usize>()","")
    step.write_text(step.read_text().replace("extend_from_slice(d.children(root))","extend_from_slice(&d.children(root))"))
    phase.write_text(s+endpoint+prepare+keys+children)
suites=[
    ("tree","3d",["--lib","--","--include-ignored","--test-threads=1","tree::overlap_tests"]),
    ("refresh","3d",["--lib","--","--include-ignored","--test-threads=1","fallback_tests::","expand_tests::","restore_contract::","broadphase::"]),
    ("topology","3d",["--test","topology","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
