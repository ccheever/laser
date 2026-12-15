from pathlib import Path
import shutil

def replace(s,a,b,value):
    i=s.index(a)
    j=s.index(b,i)
    return s[:i]+value+s[j:]

def overlay(s):
    s=replace(s,"pub(crate) struct Carried<C>","/// A resident host",Path("oracle/adapter/channel.rs").read_text()+"\n")
    s=replace(s,"        self.carried.inbox.cancel","    /// Whether a call",'''        let mut w=self.carried.inbox.lock();
        let released=ses_carrier_cancel(&mut w.h,ticket).unwrap();
        if released>>32!=0 {drop(take(&mut w.payloads,(released>>32) as u32));}
        if released as u32!=0 {drop(take(&mut self.carried.capabilities,released as u32));}
        w.observe();
        #[cfg(test)]
        {
            self.carried.probe.remove(&ticket);
            self.carried.work.remove();
        }
    }

''')
    s=s.replace("!self.carried.sent.is_empty()","ses_carrier_pending(&self.carried.inbox.lock().h).unwrap()")
    s=replace(s,"        self.carried.inbox.lock().reset","    /// Open a hostless",'''        let mut w=self.carried.inbox.lock();
        let n=ses_carrier_retire(&mut w.h).unwrap();
        w.payloads.clear();
        w.observe();
        drop(w);
        self.carried.running=None;
        self.carried.failure=None;
        self.carried.capabilities.clear();
        #[cfg(test)]
        {
            self.carried.probe.clear();
            self.carried.work.visit(n as usize);
        }
        let _=n;
    }

''')
    s=s.replace("        let exe = exact_engine_carrier::built(app)?;",'''        let request=ses_built_carrier(0,0,1,1).unwrap();
        let exe=match request.op {
            1=>exact_engine_carrier::built(app)?,
            _=>unreachable!(),
        };''')
    s=replace(s,"        Self {\n            process,","    }\n}",'''        Self::links(process,None,false)
''')
    s=replace(s,"        Self {\n            process,","    /// Link the writer",'''        Self::links(process,Some(module),false)
    }

    fn links(process:Carrying,module:Option<ModuleFactory>,collection:bool)->Self {
        let bits=ses_carrier_links(module.is_some(),collection).unwrap();
        Self {
            process,
            select_startup: if bits&1!=0 {select_startup} else {|_| Ok(crate::startup::start_process_app)},
            origin: if bits&2!=0 {Some(crate::origin::start)} else {None},
            prepare_collection: if bits&4!=0 {Some(crate::origin::PreparedCollection::compile_in)} else {None},
            module:module.filter(|_| bits&8!=0),
            collection: if bits&16!=0 {Some(crate::origin::start_module)} else {None},
        }
    }

''')
    s=replace(s,"        self.origin = Some","    }\n}",'''        Self::links(self.process,self.module,true)
''')
    s=s.replace("with_collection_module(mut self)","with_collection_module(self)")
    s=replace(s,'    if !exists("app.ts")', '\n}\n\nfn start_module','''    if ses_carrier_select(0,exists("app.ts")?).unwrap()==2 {
        return Ok(crate::startup::start_process_app);
    }
    match ses_carrier_select(1,exists("data/Cargo.toml")?).unwrap() {
        3=>Err(message(3,"","","")),
        4=>Ok(start_module),
        _=>unreachable!(),
    }''')
    s=replace(s,"        let module = carriers","        match plan {",'''        match ses_carrier_start(carriers.module.is_some(),matches!(&plan,AppPlan::Collection(_)),carriers.collection.is_some()).unwrap() {
            0=>return Err(message(4,"","","")),
            1=>return Err(message(2,"","","")),
            2|3=>(),
            _=>unreachable!(),
        }
        let module=carriers.module.take().unwrap();
''')
    s=s.replace("carriers.collection.ok_or(COLLECTION_LINK)?","carriers.collection.unwrap()")
    s=s.replace("if exact_core_plan::has_app_sources(compiled.plan()) {","if ses_carrier_engine(exact_core_plan::has_app_sources(compiled.plan())).unwrap()==1 {")
    s=s.replace('Err("The app.ts module thread closed. Reopen the session.".into())','Err(message(5,"","",""))')
    s=s.replace("    let inbox = carried.inbox.clone();","    let inbox = carried.inbox.clone();\n    assert!(ses_carrier_new(&mut inbox.lock().h,true).unwrap());")
    s=s.replace('format!("{name}: {why}")','message(0,name,&why.to_string(),"")')
    for action in ('read','compile'):
        s=s.replace('format!("'+action+' app.ts: {e}")','message(0,"'+action+' app.ts",&e.to_string(),"")')
    return s

def install(tree,dest):
    session=tree/"session"
    bindings=session/"ses_carrier_bindings"
    bindings.mkdir()
    (bindings/"Cargo.toml").write_text("""[package]
name = "ses_bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copyfile(dest/"channel.rs",bindings/"lib.rs")
    shutil.copyfile(dest/"libcarrier.a",bindings/"libcarrier.a")
    (bindings/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=carrier");
    println!("cargo:rerun-if-changed=libcarrier.a");
}
''')
    manifest=session/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nses_bindings = {path = "ses_carrier_bindings"}\n',1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len("dependencies = [")
    lock.write_text(body[:i]+'\n "ses_bindings",'+body[i:]+
        '\n[[package]]\nname = "ses_bindings"\nversion = "0.1.0"\n')
    path=session/"src/carried.rs"
    path.write_text(overlay(path.read_text()))
