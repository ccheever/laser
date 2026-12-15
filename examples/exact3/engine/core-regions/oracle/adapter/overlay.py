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
    gated.write_text(gated.read_text().replace("self.charged = self.charged.saturating_add(bytes);","self.charged = regions_k::ffi::cr_charge(self.charged as u64,bytes as u64).unwrap() as usize;")
        .replace("self.charged > exact_plan::strings::MAX_STRING","regions_k::ffi::cr_refused(self.charged as u64).unwrap()")
        .replace('format!("{path}:{}:{key}", key.len())','address(path,key)'))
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
