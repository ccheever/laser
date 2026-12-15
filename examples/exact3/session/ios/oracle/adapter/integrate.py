"""Create the test overlay. Replace methods in the scratch crate only."""
from pathlib import Path
import os,re,shutil
here=Path(__file__).parent

def patch(s,name,body,after=''):
    start=s.index("fn "+name,s.index(after))
    indent=re.match(" *",s[s.rfind("\n",0,start)+1:])[0]
    begin=s.index("{",start)+1
    end=s.index("\n"+indent+"}",begin)
    return s[:begin]+"\n"+body+s[end:]

def once(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)

def pool(s):
    for m in re.finditer(r"^fn (\w+)[^{]*\{(.*?)^\}",(here/"pool.rs").read_text(),re.S|re.M):
        s=patch(s,m[1]+"(" if m[1]!="wait_for_slot" else m[1]+"<",m[2])
    s=s[:s.index("            let mut free = Vec::new();")]+(here/"reserve.rs").read_text()+s[s.index("            let stamp = SystemTime"):]
    s=once(s,"Err(error) if !created => return Err(error.into()),","")
    s=once(s,"let cleanup = || {","""let decision=crate::k::ios_boot_failure(created,retry,retryable).unwrap();
                    if decision==0 { return Err(error.into()) }
                    let cleanup = || {""")
    s=once(s,"if retry || !retryable {","if decision==1 {")
    a=s.index("            if !live || Self::expired")
    b=s.index("                    if let Err(error)",a)
    s=s[:a]+"""            let claimed=leases.iter().any(|l| l.resource==row.resource() && l.alive);
            if crate::k::ios_reap(live,claimed,row.idle,now).unwrap() {
"""+s[b:].replace("                }\n            }\n        }\n        if errors","            }\n        }\n        if errors",1)
    s=once(s,"if row.disposable && row.id.is_empty() {","if crate::k::ios_authority(row.id.is_empty(),row.disposable,true,true,true).unwrap()==0 {")
    s=once(s,'if found.is_some_and(|(_, d)| d["name"] != row.name) || !row.name.starts_with(PREFIX) {',
           'if crate::k::ios_authority(row.id.is_empty(),row.disposable,row.name.starts_with(PREFIX),found.is_some(),found.is_some_and(|(_,d)|d["name"]==row.name)).unwrap()==2 {')
    a=s.index("        if self.row.app.as_ref()")
    b=s.index("                return Err(",a)
    s=s[:a]+"""        let known=self.row.app.as_ref()==Some(&product.identifier)
            || self.row.alternate.as_ref()==Some(&product.identifier);
        let action=crate::k::ios_install(false,self.row.app.is_some(),self.row.alternate.is_some(),known).unwrap();
        if action!=0 {
            if action==2 {
"""+s[b:]
    s=once(s,"if self.row.app.is_some() && self.row.alternate.is_some() {",
           "let action=crate::k::ios_install(true,self.row.app.is_some(),self.row.alternate.is_some(),false).unwrap();\n        if action==2 {")
    s=once(s,"let slot = if self.row.app.is_none() {","let slot = if action==3 {")
    return s

def install(tree,crate):
    src=crate/"src"
    assert src.resolve()!=(tree/"session/ios/src").resolve()
    for file in ("pool","lib","carrier","edit","replay","design","main"):
        s=(tree/f"session/ios/src/{file}.rs").read_text()
        if file=="pool": s=pool(s)
        if file=="design": s=design(s)
        if file=="lib":
            s=library(s)
            s=once(s,'#![forbid(unsafe_code)]','''#![deny(unsafe_code)]
#[allow(unsafe_code,dead_code)]
mod k { include!(env!("IOS_ABI")); }''')
        (src/(file+".rs")).write_text(s)
    (crate/"build.rs").write_text('''fn main(){
        let dir=std::env::var("IOS_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=ios");
        println!("cargo:rerun-if-changed={dir}/libios.a");
    }
''')

def design(s):
    s=s[:s.index("    let changed =")]+(here/"design.rs").read_text()+s[s.index("\n}",s.index("    let changed =")):]
    s=once(s,"let design = contract::design_path(source).ok_or_else(missing)?;",
           """let selected=contract::design_path(source);
    let mode=crate::k::ios_prepare(selected.is_some(),current.is_some(),false,false,false,false,0).unwrap();
    if mode==1 { return Err(missing()); }
    let design=selected.unwrap();""")
    s=once(s,"match current {\n        Some(text) => text.to_owned(),\n        None =>",
           "match mode {\n        2 => current.unwrap().to_owned(),\n        _ =>")
    s=once(s,"if params.failed {","if crate::k::ios_prepare(true,false,params.failed,false,false,false,1).unwrap()!=4 {")
    return s

def bodies(s,module):
    for m in re.finditer(r"^fn (\w+)[^{]*\{(.*?)^\}",(here/(module+".rs")).read_text(),re.S|re.M):
        if m[1]=="record_tag": s+="\n"+m[0]+"\n"
        else: s=patch(s,m[1]+"(",m[2])
    return s

def library(s):
    s=bodies(s,"lib")
    s=once(s,'let draft_key = draft_key.iter().map(|byte| format!("{byte:02x}")).collect();',
        '''let mut hex=[0;64];
        let n=k::ios_key(&draft_key,&mut hex).unwrap();
        let draft_key=std::str::from_utf8(&hex[..n as usize]).unwrap().to_owned();''')
    s=once(s,"let until = Instant::now() + Duration::from_secs(30);","let started=Instant::now();")
    s=once(s,"Err(e) if Instant::now() >= until => {","Err(e) if k::ios_connect(false,started.elapsed().as_millis() as u64).unwrap()==1 => {")
    a=s.index('        if let Some(error) = value["frameRefusal"]')
    b=s.index('        self.at = serde_json',a)
    return s[:a]+'''        let frame=value["frameRefusal"].as_str();
        let input=value["inputRefusal"].as_str();
        let error=value["error"].as_str();
        match k::ios_answer(frame.is_some(),input.is_some(),value["missingInput"]==true,
                            error.is_some(),wire.get("texts").is_some()).unwrap(){
            0=>{},
            n @ 2..=5=>{
                let id=if n%2==1 {ids::SESSION_NO_TARGET} else {ids::SESSION_REFUSED};
                let msg=if n<4 {frame} else {input};
                return Err(Box::new(Diagnostic::new(id,msg.unwrap())))
            },
            6=>return Err(Box::new(Diagnostic::new(ids::SESSION_REFUSED,error.unwrap()).fix(
                Fix::command("Show visible content", Applicability::None, ["exact","show","ios"])))),
            7=>return Err(refused(error.unwrap())),
            _=>unreachable!()
        }
'''+s[b:]
