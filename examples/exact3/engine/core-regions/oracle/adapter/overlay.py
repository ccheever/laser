from pathlib import Path

def replace(path, start, end, fragment):
    text=path.read_text()
    a=text.index(start)
    b=text.index(end,a+len(start))
    path.write_text(text[:a]+fragment+"\n"+text[b:])

def snippet(name):
    return Path("oracle/adapter",name+".rs").read_text()

def apply(src):
    replace(src/"template.rs","pub fn address(","/// One direct binding",snippet("template"))
    replace(src/"template/delivered.rs","/// The resource","impl Forest {",snippet("delivered"))
    replace(src/"template/components.rs","/// Classify","/// Lowered once",snippet("projection")+snippet("components"))
    mounted=src/"mounted.rs"
    replace(mounted,"    pub fn new(","/// Decode only",snippet("mounted"))
    mounted.write_text(mounted.read_text().replace("use alloc::collections::BTreeMap;","").replace("BTreeMap<SlotId, (NodesId, Option<StrId>)>","Vec<u64>"))
    lib=src/"lib.rs"
    replace(lib,"fn typed(","pub mod mounted;",snippet("lib"))
    lib.write_text(lib.read_text().replace("let mut repeats = BTreeMap::new();","let mut repeats = Counts::new(items.len());")
        .replace("BTreeMap<String, usize>","Counts")
        .replace("map(|before| kept.at(before)));","map(|before| kept.at(before)),items.len());")
        .replace("self.0 = self.0.saturating_add(bytes);","self.0 = regions_k::ffi::cr_charge(self.0 as u64,bytes as u64).unwrap() as usize;")
        .replace("self.0 > exact_plan::strings::MAX_STRING","regions_k::ffi::cr_refused(self.0 as u64).unwrap()"))
    gated=src/"gated.rs"
    replace(gated,"                    let needs_parent =", "                    rows.push(node);",snippet("gate"))
    replace(gated, "    fn outer(&mut self, bytes:", "    fn text(", snippet("debit"))
    code=gated.read_text().replace('format!("{path}:{}:{key}", key.len())','address(path,key)')
    code=code.replace('    charged: usize,','    state: regions_k::ffi::CrGateWalk,')
    code=code.replace("""    /// How many open nodes of the gate's enclose the node being rendered.
    inside: usize,
    track_owned: bool,
""","")
    code=code.replace("""        charged: 0,
        track_owned: hook.as_deref().is_some_and(Sole::tracks_owned),""","""        state: regions_k::ffi::CrGateWalk {
            track: hook.as_deref().is_some_and(Sole::tracks_owned),
            ..Default::default()
        },""").replace("        inside: 0,","")
    code=code.replace("walk.charged +", "walk.state.charged as usize +")
    code=code.replace("branch.to_string()", "crate::branch_key(branch)")
    gated.write_text(code)
    branch="""        let (tag,present,payload)=match &subject{
            Value::Option(v)=>(1,v.is_some(),v.as_deref()),
            Value::Bool(v)=>(0,*v,None),
            _=>(2,false,None)
        };
        let branch=regions_k::ffi::cr_branch(MATCHING,tag,present).unwrap() as usize;
        if branch==2 {return Err(mismatch);}
        let value=PAYLOAD;
"""
    replace(gated,"        let (branch, value) = match self.p.regions","        let frame = Enclosing",branch.replace("MATCHING","self.p.regions[region as usize].kind==RegionKind::Match").replace("PAYLOAD","payload.cloned()"))
    replace(lib,"            let (branch, value) = match p.regions","            return emit(",branch.replace("MATCHING","p.regions[region as usize].kind==exact_plan::RegionKind::Match").replace("PAYLOAD","payload"))
    template=src/"template.rs"
    replace(template,"pub fn interval(","impl Template {",snippet("plan")+snippet("topology"))
    replace(template,"fn is_literal_code(","/// The panel link", """fn is_literal_code(code:&[u8])->bool{
        regions_k::ffi::cr_literal_argument(code).unwrap()
    }
    fn code_reads_external(code:&[u8])->bool{
        regions_k::ffi::cr_external(code).unwrap()
    }""")
    replace(src/"template/delivered.rs","impl Forest {", "#[cfg(test)]", snippet("landing"))
    code=mounted.read_text()
    mounted.write_text(code[:code.index("    use exact_js_value::")]+snippet("named"))
    delivered=src/"template/delivered.rs"
    delivered.write_text(delivered.read_text()
        .replace("use exact_core_eval::{instruction, run, ResourcePart};","use exact_core_eval::{run, ResourcePart};")
        .replace("use exact_plan::{bytes::Reader, Items, Stdlib};","use exact_plan::Items;\n#[cfg(test)]\nuse exact_plan::Stdlib;"))
    comp=src/"template/components.rs"
    comp.write_text(comp.read_text().split("/// Lowered once")[0]+snippet("calls"))
    template.write_text(template.read_text()+"\npub(crate) use components::programs;\n")
    replace(lib,"    fn append_keys(", "/// A key's evaluation",snippet("matching"))
    lib.write_text(lib.read_text().replace("raw.text_len().saturating_add(24)", "regions_k::ffi::cr_key_bytes(raw.text_len() as u64).unwrap() as usize"))
    for path, end in [(lib,"    budget.charge(value.text_len()"),(gated,"        self.outer(value.text_len()")]:
        begin="let value = match run(body, "
        start=path.read_text().index(begin)
        call=path.read_text()[start+len("let value = match "):].split(" {")[0]
        replace(path,begin,end,"""let result = """+call+""";
        let action=regions_k::ffi::cr_text(result.is_err(),result.as_ref().is_err_and(|e|e.refused()),result.as_ref().is_ok_and(|v| v.is_str())).unwrap();
        let value=match action {
            0=>return Ok(None),
            1=>return Err(result.unwrap_err()),
            2=>return Err(Trap::TypeMismatch{pc:body.last().map_or(0,|s|s.pc),op:Opcode::Return}),
            3=>result.unwrap(),
            _=>unreachable!()
        };""")
    source=lib.read_text()
    for kind,method in enumerate(["bound","item","index"]):
        start=source.index("        if self.forwards_payload()")
        end=source.index("\n    }",start)
        source=source[:start]+f"""        match regions_k::ffi::cr_payload(self.region.is_some(),self.value.is_some(),self.index.is_some(),u32::from(depth),{kind}).unwrap(){{
            0=>Err(Trap::BadScope{{pc,depth}}),
            1=>Ok(self.value.unwrap().clone()),
            2=>Ok(Value::Number(self.index.unwrap() as f64)),
            3=>{{if let Some(record)=self.track{{record(template::WindowRead::Enclosing)}} self.outer.{method}(depth,pc)}},
            4=>self.outer.{method}(depth-1,pc),
            _=>unreachable!()
        }}"""+source[end:]
    source=source[:source.index("    fn forwards_payload")]+source[source.index("}\nimpl Scope for Item"):]
    for owner,region in [("Item","self.region.map_or(1u64<<32,u64::from)"),("ComponentFrame","u64::from(self.carrier_region)")]:
        start=source.index("    fn cut(",source.index("impl Scope for "+owner))
        end=source.index("    fn clock",start)
        source=source[:start]+"""    fn cut(&self,region:Option<u32>)->Option<u16>{
            let own="""+region+""";
            let wanted=region.map_or(1u64<<32,u64::from);
            let cut=regions_k::ffi::cr_cut(own,wanted,u32::MAX).unwrap();
            if cut==0{return Some(0)}
            u16::try_from(regions_k::ffi::cr_cut(own,wanted,u32::from(self.outer.cut(region)?)).unwrap()).ok()
        }
"""+source[end:]
    lib.write_text(source)
    replace(lib,"        let Some(index) = derive.checked_sub(self.props_start)", "                let prior = self.outer.reads()", """
        let index=derive.wrapping_sub(self.props_start) as usize;
        let (len,captured,cached)=match &self.props{
            Props::Captured(values)=>(values.len(),true,false),
            Props::Lazy{args,cache}=>(args.len(),false,cache.get(index).is_some_and(Option::is_some))
        };
        let request=regions_k::ffi::cr_prop(self.props_start,derive,crate::count32(len)?,captured,cached,depth as u64).unwrap();
        match (&mut self.props,request){
            (Props::Captured(values),1)=>Ok(Some(values[index].clone())),
            (Props::Lazy {cache,..},2)=>{
                let (value,reads)=cache[index].as_ref().unwrap();
                if let Some(cells)=self.outer.reads(){cells.extend(reads)}
                Ok(Some(value.clone()))
            }
            (_,4)=>Err(Trap::CallDepth{pc}),
            (Props::Lazy {args,cache},3)=>{
""")
    replace(lib,"        // Every key is validated","    /// An item's identity",snippet("visit"))
    replace(lib,"    let Some((_, value)) = context.owner_slot", "pub(crate) struct Item", """
    let value=context.owner_slot(id.0);
    match regions_k::ffi::cr_slot(false,value.is_some(),track_owned).unwrap(){
        0=>outer.slot(id,pc),
        op=>{
            if op==3 {if let Some(cells)=outer.reads(){cells.insert(id.0 as usize);}}
            Ok(value.unwrap().1.clone())
        }
    }
}
""")
    lib.write_text(lib.read_text().replace("if let Some(v) = self.initializing.get(&id.0) {\n            return Ok(v.clone());",
        "let v=self.initializing.get(&id.0);\n        if regions_k::ffi::cr_slot(v.is_some(),false,false).unwrap()==1 {\n            return Ok(v.unwrap().clone());")
        .replace("if depth != 0 {\n            self.outside();","if regions_k::ffi::cr_outside(true,u32::from(depth)).unwrap() {\n            self.outside();"))
    from adapter.walk import install
    install(gated,True)
    template.write_text(template.read_text()+"\n"+snippet("child"))
    gated.write_text(gated.read_text().replace("        frame: Enclosing,", "        mut frame: Enclosing,"))
    replace(gated,"        self.outer(prefix.len()", "    /// The children of `group`",
        snippet("arm").replace("INITIALIZE",snippet("init").replace("FRAME","&mut init").replace("INIT","init.initializing")))
    replace(gated,"        match self.initializing.get(&id.0) {","    fn derive(", """
        let value=self.initializing.get(&id.0);
        match regions_k::ffi::cr_slot(value.is_some(),false,false).unwrap(){
            1=>Ok(value.unwrap().clone()),
            _=>self.frame.slot(id,pc)
        }
    }
""")
    install(template,False)
    replace(template,"                    for (slot, body) in &self.initializers[next]", "                    Ok(core::mem::take(&mut frame.initializing))",
        "                    let programs=&self.initializers; let bodies=programs.arm(next);\n"+snippet("init").replace("FRAME","frame").replace("INIT","frame.initializing"))
    from adapter.forest import wire
    wire(template,replace)
    template.write_text(template.read_text().replace("BindingsId, NodesId, Opcode, Plan,", "BindingsId, NodesId, Plan,")
        .replace("fn push_decimal(", "#[cfg(test)]\nfn push_decimal(")+"\n#[cfg(test)]\nuse exact_plan::Opcode;\n")
    # Resume the suspended read owner even when evaluation trapped.
    lib.write_text(lib.read_text().replace("cache: Vec<Option<(Value, BTreeSet<usize>)>>",
        "cache: Vec<Option<(Value, Vec<u64>)>>").replace("cells.extend(reads)","replay_reads(cells,reads)")
        + "\n" + snippet("reads"))
    replace(lib, "                let reads = match (prior, self.outer.reads())", "                Ok(Some(value))", """
                let (reads,publish)=finish_reads(prior,self.outer.reads(),value.is_ok());
                if !publish {return Err(value.unwrap_err())}
                let value=value.unwrap();
                cache[index]=Some((value.clone(),cell_ids(&reads)));
""")
    for path in (gated,template):
        replace(path,"let reads = match (scope.reads(), earlier)", "result.map_err(|e| e.at(ReadSite::Region(region)))?",
            "let (reads,_) = crate::finish_reads(earlier,scope.reads(),result.is_ok());\n        ")
    replace(template,"        let link = core::iter::successors(self.call", "/// Restores a caller", snippet("enclosing"))
    replace(template,"        let same = *reads == self.reads;", "        same && value.is_ok_and", """
        let latest = core::mem::replace(reads, earlier);
        let same = regions_k::ffi::cr_check_style(&crate::cell_ids(&self.reads),
            &crate::cell_ids(&latest),value.is_ok()).unwrap();
""")
    from adapter.memo import install as install_memo
    install_memo(lib,template,gated,comp,replace)
    code=gated.read_text().replace("self.track_owned","self.state.track")
    gated.write_text(code)
