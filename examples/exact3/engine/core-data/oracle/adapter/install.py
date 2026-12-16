"""Overlay only tested entry points in scratch. No changes to the reference tree."""
from pathlib import Path
from .checks import instrument, test_executable, forbid_skips, edge_cases, paths, check_answers, check_data, overflow, other_answers
import os, shutil, re, json, hashlib

def install(src):
    def replace(file,old,new):
        p=src/file
        s=p.read_text()
        assert s.count(old)==1,old
        p.write_text(s.replace(old,new))
    def section(file,first,last,code):
        p=src/file
        s=p.read_text()
        start=s.index(first)
        end=s.index(last,start)
        p.write_text(s[:start]+code+s[end:])
    def body(file,fn,code):
        p=src/file
        s=p.read_text()
        start=s.index('{',s.index('fn '+fn+'('))
        end=start+1
        depth=1
        while depth:
            depth+=(s[end]=='{')-(s[end]=='}')
            end+=1
        p.write_text(s[:start+1]+'\n'+code+'\n'+s[end-1:])
    replace("lib.rs","extern crate alloc;","extern crate alloc;\nextern crate cd_bridge as k;")
    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/shapes.rs").read_text())
    # Keep one K directory per Data. The same fetch row resolves resource
    # links during lowering and subsequent mutation sends.
    section("lib.rs","    let fetches: BTreeMap<_, _>", "    let mut samples", "    let live=Directory::from_plan(plan,SENDS)?;\n")
    section("lib.rs","        let signature = plan", "            .ok_or_else(|| format!(\"declare the source signature",
            "        let signature = live.signature(row.source.0).map(|i|&plan.sources[i])\n")
    section("lib.rs","            fetch: fetches", "                .map(|r| {",
            "            fetch: live.fetch(row.source.0).map(|i|&plan.fetches[i])\n")
    replace("lib.rs","    mutation_by_slot: BTreeMap<exact_plan::SlotsId, usize>,","")
    replace("lib.rs","    fetch_by_source: BTreeMap<u32, usize>,","")
    section("lib.rs","        mutation_by_slot: if SENDS", "        next: 1,", "")
    section("lib.rs","        fetch_by_source: plan", "        fetch_link: fetch,", "")
    replace("lib.rs","live: HashMap<u64, (Capability, Target)>,","live: Directory,")
    replace("lib.rs","live: HashMap::new(),","live,")
    body("lib.rs","target","self.live.target(cap)")
    replace("lib.rs","let Some((_, target)) = self.live.remove","let Some(target) = self.live.remove")
    replace("mutations.rs","opening: BTreeMap<usize, usize>","opening: crate::pages::projection::KeyCharges")
    replace("mutations.rs","    assigned: BTreeSet<usize>,\n    sent: u64,","    sent: u64,")
    replace("mutations.rs","self.opening.contains_key(&i)","self.opening.staged(i,0)!=0")
    replace("mutations.rs","result.opening.get(&index).copied().unwrap_or(0)","result.opening.staged(index,0)")
    replace("mutations.rs","result.opening.remove(&index).is_some()","result.opening.staged(index,2)!=0")
    replace("mutations.rs","result.assigned.insert(index);","result.opening.staged(index,3);")
    replace("mutations.rs","            assigned,\n            opens,","            opening,\n            opens,")
    replace("mutations.rs","assigned.contains(&index)","opening.staged(index,4)!=0")
    replace("mutations.rs","*self.opening.entry(index).or_default() += 1;","self.opening.staged(index,1);")
    for file in ("lib.rs","mutations.rs"):
        replace(file,"prepared.cancelled.sort_unstable();","assert!(crate::k::cd_sort_cancelled(&mut prepared.cancelled).unwrap());")
    replace("mutations.rs","self.fetch_by_source.get(&source.0).copied()","self.live.fetch(source.0)")
    replace("mutations.rs","        assigned: BTreeSet<usize>,","        assigned: impl IntoIterator<Item=usize>,")
    section("book.rs","        let assigned: alloc::collections::BTreeSet", "        if assigned.is_empty()",
            "        let assigned=self.live.assignments(writes);\n")
    replace("book.rs","Data::mutations(self, plan, sends, assigned, head, landed)",
            "Data::mutations(self, plan, sends, assigned.into_iter().map(|i|i as usize), head, landed)")
    replace("book.rs","let live: BTreeMap<_, _> = self.live.iter().collect();","let live=&self.live;")
    section("book.rs","        let mut live_keys:", "        for ticket in live_keys",
            "        let live_keys=self.live.ids();\n")
    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/directory.rs").read_text())
    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/number.rs").read_text())
    replace("book.rs","let mut ticket_map = BTreeMap::new();","let mut ticket_map=crate::Directory::default();")
    for file in ("book.rs","members.rs","mutations.rs"):
        if file!="book.rs":
            replace(file,"ticket_map: &mut BTreeMap<u64, u64>", "ticket_map: &mut crate::Directory")
        section(file,"let next = ticket_map.len() as u64;","out.extend_from_slice(&mapped",
                "let mapped=ticket_map.number(cap.ticket());\n            ")
    section("book.rs","            let next = ticket_map.len() as u64;", "        }\n        out.extend_from_slice(&(self.pending",
            "            ticket_map.number(ticket);\n")
    replace("book.rs","\n        ticket_map\n","\n        ticket_map.into_pairs()\n")
    body("lib.rs","state", """let retired=usize::try_from(cap.ticket).is_ok_and(|t| self.retired.contains(t));
        match k::cd_state(self.target(cap).is_some(),retired,cap.ticket,self.next).unwrap() {
            1=>TicketState::Live,2=>TicketState::Consumed,3=>TicketState::Cancelled,
            4=>TicketState::Unknown,_=>unreachable!(),
        }""")
    section("book.rs","        [mutation, poll]", "    }\n    fn step_poll", """        let (at,kind,index)=match mutation {
            None=>(0,0,0),
            Some((ms,due))=>{
                let (kind,i)=match due {
                    Due::Then(i)=>(1,i),Due::Queue(i)=>(2,i),Due::Timer(i)=>(3,i),
                    Due::Poll(i)=>(4,i),Due::LiveTime=>(5,0),
                };
                (ms.to_bits(),kind,i as u64)
            }
        };
        let (time,row)=match poll {
            Some((ms,Due::Poll(i)))=>(ms.to_bits(),i as u64),
            None=>(0,0),_=>unreachable!()
        };
        match crate::k::cd_due_choice(at,kind,index,poll.is_some(),time,row).unwrap(){
            0=>None,1=>mutation,2=>poll,_=>unreachable!()
        }
""")
    p=src/"terminal_surface.rs"
    s=p.read_text()
    p.write_text(s[:s.index("impl Default")]+s[s.index("pub type Project"):s.index("pub(super) struct Samples")]+Path("oracle/adapter/terminal.rs").read_text()+Path("oracle/adapter/terminal_store.rs").read_text())
    section("lib.rs","            term_samples\n","        } else if sampled_host {",
            """            term_samples.get_or_insert_with(||
                Box::new(terminal_surface::Samples::new(initial, project))).push(resources.len());
""")
    replace("book.rs",".map_or(&[], |surf| &surf.rows)",".map_or(&[], |surf| surf.rows())")
    replace("book.rs","(surf.sample != sample).then(|| core::mem::replace(&mut surf.sample, sample))","surf.replace(sample)")
    replace("book.rs","s.rows.binary_search(&index).is_ok()","s.contains(index)")
    replace("book.rs","&s.sample))","&s.sample()))")
    p=src/"viewport.rs"
    s=p.read_text()
    p.write_text(s[:s.index("pub fn with_host_body")]+s[s.index("pub const fn from_points"):s.index("fn project_segment")]+Path("oracle/adapter/viewport.rs").read_text())
    p=src/"terminal_reload.rs"
    s=p.read_text()
    p.write_text(s[:s.index("/// Extract settled")]+Path("oracle/adapter/reload.rs").read_text())
    replace("lib.rs",'format!("{:016x}{:016x}", draw(), draw())',"""{
        let mut bytes=[0;32];
        assert!(k::cd_account_seal(draw(),draw(),&mut bytes).unwrap());
        String::from_utf8(bytes.to_vec()).unwrap()
    }""")
    replace("book.rs",'r.source == "exactAccount"','crate::k::cd_account_cache(true,r.source.as_bytes()).unwrap()')
    body("lib.rs","new",'''let mut dst=vec![0;20+code.len()+message.len()+2*reason.len()];
        let n=k::cd_failure_new(code.as_bytes(),message.as_bytes(),reason.as_bytes(),&mut dst).unwrap();
        Self(Cause::Report(Value::from_bytes(&dst[..n as usize]).expect("K report")))''')
    body("pages/projection.rs","within_steps","crate::k::cd_within_steps(pages as u64,items as u64).unwrap()")
    body("pages/projection.rs","length_index","crate::k::cd_length_index(field.is_some(),field.unwrap_or(0) as u64).unwrap() as usize")
    body("pages/projection.rs","resource_at",'''let v=crate::k::cd_resource_at(local_slots as u64,cell as u64).unwrap();
        (v!=u64::MAX).then_some(v as usize)''')
    body("pages.rs","cell","crate::k::cd_cell(slots as u64,resources as u64,0,ordinal as u64,part as u32).unwrap() as usize")
    with (src/"pages.rs").open("a") as f:
        f.write(Path("oracle/adapter/transition.rs").read_text())
    body("pages.rs","count","self.transition(delta)[0] as usize")
    section("pages.rs","    if matches!(change.delta, Delta::Keep)", "    pages.projection.invalidate", """
    let mode=pages.transition(&change.delta)[1];
    if mode==0 {return;}
    let appending=mode==1;
""")
    replace("pages.rs","let more = state.continuation().is_some();","let flags=crate::k::cd_page_flags(state.continuation().is_some(),count.try_into().unwrap(),self.max.try_into().unwrap()).unwrap();")
    replace("pages.rs","has_more: more && count < self.max","has_more: flags==1")
    replace("pages.rs","capped: more && count == self.max","capped: flags==2")
    with (src/"members.rs").open("a") as f:
        f.write(Path("oracle/adapter/member_keys.rs").read_text())
    replace("members.rs","keys: BTreeMap<String, usize>", "keys: MemberKeys")
    replace("members.rs","live.keys.get(&key) {\n                Some(&id)", "live.keys.visit(&key) {\n                Some(id)")
    section("members.rs","        live.keys.retain(", "        // Keep the stable ordinals", """
        for id in live.keys.sweep() {
            if let Some(cap)=live.by_id[id as usize].take().and_then(|m|m.asked.active) {
                cancel.push(cap);
            }
        }
""")
    section("members.rs","        issuing.sort_unstable_by_key", "            let target = Target::Member", """
        let mut keys=Vec::new();
        keys.try_reserve(issuing.len())?;
        keys.extend(issuing.iter().map(|r|r.0 as u64));
        let mut order=Vec::new();
        order.try_reserve(keys.len())?;
        order.resize(keys.len(),0);
        if !Directory::try_new()?.0.get_mut().issue_order(0,&keys,&mut order)
            .map_err(|_|CoreFault::AllocationRefused)? {
            return Err(CoreFault::AllocationRefused);
        }
        let mut slots=Vec::new();
        slots.try_reserve(issuing.len())?;
        slots.extend(issuing.into_iter().map(Some));
        for i in order {
            let (_,at,family,id,work)=slots[i as usize].take().unwrap();
""")
    shutil.copyfile("oracle/adapter/sweeps.rs",src/"members/sweeps.rs")
    shutil.copyfile("oracle/adapter/due.rs",src/"mutations/due.rs")
    section("polls.rs","fn find_number","#[cfg(test)]",Path("oracle/adapter/polls.rs").read_text()+"\n")
    section("mutations.rs","let work = if let Some(fetch) = fetch {","#[cfg(not(exact_core_no_std))]", """let params=fetch.map_or(0,|i|plan.sources[plan.fetches[i].source.0 as usize].params.len);
            let kind=crate::k::cd_work_kind(fetch.is_some(),self.fetch_link.is_some(),CALLS,args.len().try_into().unwrap(),params).unwrap();
            let work=if kind==2{
                let link=self.fetch_link.unwrap();
                let decl=&plan.fetches[fetch.unwrap()];
                """)
    replace("mutations.rs","} else if CALLS {","} else if kind==1 {")
    replace("mutations.rs","!parallel || seq >= self.concluded","crate::k::cd_conclude(parallel,seq,self.concluded).unwrap()")
    replace("mutations.rs",'''*count = count
                    .checked_add_signed(delta)
                    .ok_or(CoreFault::InvalidPlan)?;
                if ended.is_some_and(|landed| landed || *count == 0)''','''let next=crate::k::cd_adjust((*count).try_into().map_err(|_|CoreFault::InvalidPlan)?,delta>0,ended.is_some(),ended==Some(true)).unwrap();
                if next>>32==2 {return Err(CoreFault::InvalidPlan);}
                *count=usize::try_from(next & u64::from(u32::MAX)).unwrap();
                if next>>32==1''')
    replace("lib.rs","count(work, q.early.len() + 1);","count(work,k::cd_release_count(q.early.len().try_into().unwrap(),0,true).unwrap() as usize);")

    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/tables.rs").read_text())
    body("lib.rs","stand_in_fits",'''let (types,fields,_)=cd_tables(plan);
        k::cd_stand_in_fits(&types,&fields,ty.0).unwrap()''')
    body("lib.rs","same_type",'''let (types,fields,_)=cd_tables(plan);
        k::cd_same_type(&types,&fields,a.0,b.0).unwrap()''')
    body("members.rs","param", """let i=crate::k::cd_parameter(index.into(),self.1.len().try_into().unwrap()).unwrap();
        self.1.get(i as usize).cloned().ok_or(Trap::BadParam{pc,index})""")
    replace("lib.rs","match args.iter().position(|arg| !finite(arg)) {","""let mut pool=vec![];
        let mut bounds=vec![];
        for arg in args{
            pool.extend(arg.to_bytes());
            bounds.push(pool.len().try_into().unwrap());
        }
        let invalid=k::cd_first_invalid(&bounds,&pool).unwrap();
        match (invalid!=u32::MAX).then_some(invalid as usize) {""")
    body("lib.rs","finite","k::cd_finite(&value.to_bytes()).unwrap()")
    p=src/"host_facts.rs"
    s=p.read_text()
    # Carry public Rust record layouts. K supplies the strings and the
    # operation tag that selects which row to project.
    data=s[s.index("#[derive(Clone, Debug, PartialEq, Eq)]"):s.index("pub fn is_host_resource")]
    data=data.replace('"embedded".into()', 'cd_default(4)').replace('"en-US".into()', 'cd_default(0)',1).replace('"en-US".into()', 'cd_default(2)').replace('"UTC".into()', 'cd_default(3)').replace("String::new()","cd_default(1)")
    p.write_text(s[:s.index("pub fn plan_reads_surface")]+data+Path("oracle/adapter/host.rs").read_text())
    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/sample_rows.rs").read_text())
    before="    Ok(Box::new(Data::<SENDS, CALLS, MEMBERS, PAGINATED> {"
    replace("lib.rs",before,"    if let Some(group)=term_samples.as_mut() {group.publish();}\n"+before)
    for module,var,book_arg in [("host_facts","host_samples","h"),("viewport","samples","v")]:
        replace(module+".rs","pub rows: Vec<usize>","pub rows: crate::SampleRows")
        replace("lib.rs",f"Box::new({module}::Samples {{\n                        rows: Vec::new(),",
                f"Box::new({module}::Samples {{\n                        rows: SampleRows::default(),")
        before="    Ok(Box::new(Data::<SENDS, CALLS, MEMBERS, PAGINATED> {"
        replace("lib.rs",before,f"    if let Some(group)={var}.as_mut() {{group.rows.publish();}}\n"+before)
        replace("book.rs",book_arg+".rows.binary_search(&index).is_ok()",book_arg+".rows.contains(index)")
    replace("book.rs","|view| &view.rows)","|view| &view.rows.published)")
    replace("book.rs","|h| &h.rows)","|h| &h.rows.published)")
    with (src/"kept.rs").open("a") as f:
        f.write(Path("oracle/adapter/kept.rs").read_text())
    body("kept.rs","encode","cd_encode_image(self)")
    body("kept.rs","decode_for_account","cd_decode_image(plan,bytes,expected_account)")
    body("kept.rs","extract_validators","cd_validators(headers)")
    body("kept.rs","request_key_scoped","cd_request(plan,i,args,account_key)")
    with (src/"kept.rs").open("a") as f:
        f.write(Path("oracle/adapter/request.rs").read_text())
    body("kept.rs","kept_declared", """let Some(row)=plan.resources.get(i) else{return false};
        crate::k::cd_kept_declared(row.keep,row.transient,plan.fetch_named(plan.str(row.source)).is_some(),row.each.len).unwrap()""")
    replace("kept.rs",'value.contains("{secret:")','crate::k::cd_fetch_uses_secret(value.as_bytes()).unwrap()')
    body("kept.rs","valid_validator",'''let range=crate::k::cd_valid_validator(raw.as_bytes()).unwrap();
        (range!=0).then(||raw[(range>>32) as usize..usize::try_from(range & u64::from(u32::MAX)).unwrap()].to_owned())''')
    for f,bit in [("says_no_store",1),("says_vary_star",2),("forbids_keep",3)]:
        body("kept.rs",f,f'headers.iter().any(|(n,v)|crate::k::cd_forbids_keep(n.as_bytes(),v.as_bytes()).unwrap() & {bit} != 0)')
    section("pages.rs","let more = matches!(demand,", "let request = if head",'''let action=crate::k::cd_page_decide(reset,open,state.pending.is_some(),
        state.head_failure.is_some(),state.tail_failure.is_some(),state.continuation().is_some(),
        demand as u32,self.count(&delta).try_into().unwrap(),self.max.try_into().unwrap()).unwrap();
        let head=action==1 || action==3 || matches!(demand,Demand::Refresh);
        ''')
    section("pages.rs","if !open\n                || state.pending", "let Some(cursor)",'''if action!=2 {return Ok(None);}
            ''')
    section("pages.rs","if request.index == 0 {", "let delta = match answer",'''if !crate::k::cd_page_valid(request.index.try_into().unwrap(),self.chunks.len().try_into().unwrap(),
        request.generation,state.generation,state.committed.as_ref().map_or(0,|c|c.generation),
        state.continuation()==Some(&request.cursor)).unwrap(){return Err(Trap::Malformed{pc:0});}
        ''')
    section("members.rs","let now_stale = if answered", "let old = self.updates.insert(",'''let bits=crate::k::cd_member_update(member.asked.active.is_some(),was_stale,
            member.failure.is_some(),answered,member.asked.closed,member.asked.asked.is_some(),value.is_some()).unwrap() as usize;
        self.pending-=bits&1;
        self.stale=self.stale-((bits>>1)&1)+((bits>>3)&1);
        self.failed=self.failed-((bits>>2)&1)+((bits>>4)&1);
        self.changed|=bits&32!=0;
        ''')


    with (src/"lib.rs").open("a") as f:
        f.write(Path("oracle/adapter/project.rs").read_text())
    module="pages/projection.rs"
    section(module,"#[derive(Clone, Default)]\npub struct KeyCharges","pub struct Landing",Path("oracle/adapter/charges.rs").read_text()+"\n")
    replace(module,"let mut views = BTreeMap::new();",'''let mut views = BTreeMap::new();
        let (rows,code,pages,resources,types,fields)=crate::cd_projection(p);''')
    section(module,"let Some(flat) = page_derive(p, i)", "views.insert(",'''let mut v=[0u32;4];
            let status=crate::k::cd_derive(&rows,&code,i.try_into().unwrap(),&pages,&resources,&types,&fields,&mut v).unwrap();
            assert!(status<=1, "invalid Plan projection");
            if status==0 || v[0] as usize!=resource {continue;}
            let flat=PageProjection{resource,field:v[1] as usize,item:exact_plan::TypesId(v[2]),pc:v[3] as usize};
            ''')
    with (src/module).open("a") as f:
        f.write(Path("oracle/adapter/locations.rs").read_text())
    replace(module,"views: BTreeMap<usize, View>","views: Locations")
    replace(module,"let mut views = BTreeMap::new();","let mut views = Locations::default();")
    section(module,"            if reset {","        }\n    }\n\n    pub(super) fn commit_reads","""
            match crate::k::cd_release_view(reset,old.is_some()).unwrap() {
                2=>{view.previous.get_mut().take();}
                1=>*view.previous.get_mut()=old,
                _=>{}
            }
""")
    section(module,"let Value::List(pages) = pages else {","\n    }\n}", """let raw=pages.to_bytes();
        let mut dst=vec![0;raw.len()];
        let n=crate::k::cd_collect_projection(&raw,self.flat.field.try_into().unwrap(),&mut dst).unwrap();
        Value::from_bytes(&dst[..n as usize]).expect("valid checked projection")""")
    section(module,"let prefix = self.costs.as_ref().filter", "Ok(Costs {",'''let counts:Vec<u32>=if let Value::Record(fields)=page {
            fields.iter().map(|v|match v {Value::List(xs)=>xs.len().try_into().unwrap(),_=>u32::MAX}).collect()
        } else {Vec::new()};
        let prefix:Vec<u32>=self.costs.as_ref().map(|costs|costs.lengths.iter().map(|x|{let n=x.as_number().unwrap(); assert!(n.fract()==0. && (0.0..=f64::from(u32::MAX)).contains(&n)); n as u32}).collect()).unwrap_or_default();
        let mut views=Vec::new();
        for view in self.views.values() {
            views.extend([u32::try_from(view.flat.field).unwrap(),u32::try_from(view.maximum.unwrap_or(0)).unwrap(),u32::try_from(view.flat.pc).unwrap()]);
        }
        let mut draft=vec![0u32;counts.len()+1];
        let status=crate::k::cd_cache_project(previous.try_into().unwrap(),&prefix,&counts,&views,&mut draft).unwrap();
        let pc=usize::try_from(status & u64::from(u32::MAX)).unwrap();
        match status>>32 {0=>(),1=>return Err(Trap::Malformed{pc}),2=>return Err(Trap::IterationLimit{pc}),_=>return Err(Trap::ValueTooLarge{pc})}
        let lengths:Vec<_>=draft.into_iter().map(|n|Value::Number(f64::from(n))).collect();
        ''')
    section(module,"let mut code = instructions(body);", "let change = questions.get",'''let (rows,pool,pages,resources,types,fields)=crate::cd_projection(p);
    let packed=crate::k::cd_landing(body,&rows,&pool,&pages,&resources,&types,&fields).unwrap();
    assert_ne!(packed,u64::MAX-1,"invalid Plan projection");
    if packed==u64::MAX{return None;}
    let resource=(packed>>32) as usize;
    let low=packed & u64::from(u32::MAX);
    let field=(low!=u64::from(u32::MAX)).then_some(low.try_into().unwrap());
    ''')
def overlay_digests(src):
    return {str(f.relative_to(src)):hashlib.sha256(f.read_bytes()).hexdigest()
            for f in sorted(src.rglob("*.rs")) if f.name!="tests.rs"}

def integrated(run,work,crate,reference,scratch):
    owner=(scratch/"ownerabi/owner.rs").read_text()
    directory=(scratch/"indexabi/directory.rs").read_text()
    (scratch/"dirtrace.rs").write_text(instrument(directory,True,"index_"))
    os.environ["CD_DIRECTORY"]=str(scratch/"dirtrace.rs")
    traced=instrument(owner,True)
    assert traced!=owner
    (scratch/"ownertrace.rs").write_text(traced)
    os.environ["CD_OWNER"]=str(scratch/"ownertrace.rs")
    os.environ["CD_LIBDIR"]=str(scratch)
    # Trace binding entry in a temporary build product. Test files stay untouched.
    generated=Path(os.environ["CD_ABI"]).read_text()
    trace=instrument(generated)
    assert trace!=generated
    (scratch/"traced.rs").write_text(trace)
    os.environ["CD_ABI"]=str(scratch/"traced.rs")
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=cd_bridge",
        Path("oracle/adapter/bridge.rs").resolve(),"-O","-L",scratch,"-lstatic=cd","-lstatic=owner","-lstatic=directory",
        "-o",scratch/"libcd_bridge.rlib",cwd=work)
    for example in ["core_clocks","core_vectors"]:
        (crate/"examples"/(example+".rs")).unlink(missing_ok=True)
    src=crate/"src"
    counts={}
    calls={}
    killed=[]
    try:
        install(src)
        # Catch changes to all installed bodies, including rarely reached
        # branches. Compare the actual code before any test probes are added.
        actual=overlay_digests(src)
        pinned=json.loads(Path("oracle/expected_overlay.json").read_text())
        assert actual==pinned, sorted(k for k in actual if actual[k]!=pinned.get(k))
        for f in (reference/"src").rglob("tests.rs"):
            assert f.read_bytes()==(src/f.relative_to(reference/"src")).read_bytes()
        (crate/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=all={}",env!("CD_LIBDIR"));}\n')
        for package in ("exact-core-data","exact-core-fetch"):
            log=run("cargo","test","--offline","--locked","-p",package,"--","--show-output",cwd=work)
            (scratch/(package+".log")).write_text(log)
            counts[package]=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
            calls[package]=sorted(set(re.findall(r"CD_ENTER (\w+)",log)))
            assert counts[package]>0 and calls[package], (package,log[-300:])
            exe=test_executable(run,work,package)
            forbid_skips(run,calls[package],[exe,"--test-threads=1"],killed)
        # Replay public Rust inputs through the K-backed version. Keep the
        # diagnostic trace separate from generated vectors.
        probe=crate/"examples/core_vectors.rs"
        shutil.copyfile("oracle/vectors.rs",probe)
        try:
            log=run("cargo","run","--quiet","--offline","--locked","-p","exact-core-data","--example","core_vectors",cwd=work)
            calls["public_examples"]=sorted(set(re.findall(r"CD_ENTER (\w+)",log)))
            forbid_skips(run,calls["public_examples"],[scratch.parent/"debug/examples/core_vectors"],killed)
            actual=re.sub(r'CD_ENTER \w+\n','',log)
            actual=actual[actual.index("pub fn test_cd_clock_0"):]
            expected=Path("oracle/vectors.lsrk").read_text()+Path("oracle/schemas.lsrk").read_text()
            if actual!=expected:
                (scratch/"adapter-vectors.txt").write_text(actual)
                raise ValueError("public example mismatch")
        finally:
            probe.unlink()
        overflow(run,work,src)
        calls["adapter_paths"]=paths(run,work,src)
        exe=test_executable(run,work,"exact-core-data")

        forbid_skips(run,calls["adapter_paths"],[exe,"cd_path_","--test-threads=1"],killed)
        # Compare internal probes separately. They do not count toward either suite.
        for file,probe in [("mutations/due.rs","due"),("members/sweeps.rs","order"),("lib.rs","reload"),("lib.rs","binding_controls"),("lib.rs","charges_probe"),("polls.rs","modules"),("viewport.rs","constructors")]:
            with (src/file).open("a") as f:
                f.write(Path("oracle/"+probe+".rs").read_text())
        with (src/"lib.rs").open("a") as f:
            f.write(Path("oracle/reserve_refusal.rs").read_text())
        log=run("cargo","test","--offline","--locked","-p","exact-core-data","--lib","cd_trace_","--","--nocapture","--test-threads=1",cwd=work)
        probes=re.findall(r'CDV ([^\n]+)',log)
        expected=[l for l in Path("oracle/state.txt").read_text().splitlines() if l.split()[0] in ("due","order","reload","schema","poll","nopoll")]
        assert sorted(probes)==sorted(expected) and expected,(probes,expected)
        calls["additional_probes"]=sorted(set(re.findall(r"CD_ENTER (\w+)",log)))
        exe=test_executable(run,work,"exact-core-data")
        forbid_skips(run,calls["additional_probes"],[exe,"cd_trace_","--test-threads=1"],killed)
        # Freeze the calls observed through the overlay before running
        # direct wrappers. A direct test may never supply missing coverage.
        through_adapter=set().union(*calls.values())
        assert through_adapter==set(killed)
        altered=check_answers(run,exe,through_adapter)
        changed=check_data(run,exe,through_adapter)
        changed+=other_answers(run,exe,scratch.parent/"debug/examples/core_vectors",calls)
        for key,marker in [('CD_SKIP_ENTRY','CD_SKIPPED'),('CD_ALTER_ENTRY','CD_ALTERED')]:
            log=run("env",key+"=index_reserve_live",exe,"cd_control_reserve_refusal","--ignored","--nocapture")
            assert marker+" index_reserve_live" in log and '1 passed' in log
        log=run(exe,"cd_control_","--nocapture","--test-threads=1")
        calls["binding_controls"]=sorted(set(re.findall(r"CD_ENTER (\w+)",log)))
        assert set(calls["binding_controls"])<=through_adapter, set(calls["binding_controls"])-through_adapter
        forbid_skips(run,calls["binding_controls"],[exe,"cd_control_"],killed)
        overlay_entries=set()
        for f in [Path(__file__),*Path("oracle/adapter").glob("*.rs")]:
            overlay_entries.update(re.findall(r"k::(cd_\w+)\(", f.read_text()))
        assert overlay_entries<=set(killed),overlay_entries-set(killed)
        required=json.loads(Path("oracle/expected_bindings.json").read_text())
        assert required.keys()==calls.keys()
        for group,entries in required.items():
            missing=set(entries)-set(calls[group])
            assert not missing,(group,missing)
        assert set(killed)==set().union(*calls.values())
        edges=edge_cases(run,work,src)
    finally:
        (crate/"build.rs").unlink(missing_ok=True)
        shutil.copytree(reference/"src",src,dirs_exist_ok=True)
    return counts,calls,killed,edges,altered,changed
