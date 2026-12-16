from pathlib import Path
import shutil

def replace(s,a,b,value):
    i=s.index(a)
    j=s.index(b,i)
    return s[:i]+value+s[j:]

def overlay(s):
    s=s.replace("use exact_engine_api::{Call,", "use exact_engine_api::{Kind, Recovery, Call,")
    s=replace(s,"/// Development observation","pub(crate) type Delivery",Path("oracle/adapter/observer.rs").read_text()+"\n")
    s=replace(s,"#[inline(never)]","pub(crate) struct Carried<C>","")
    s=replace(s,"pub(crate) struct Carried<C>","/// A resident host",Path("oracle/adapter/channel.rs").read_text()+"\n")
    s=replace(s,"        self.carried.inbox.cancel","    /// Whether a call",'''        let mut w=self.carried.inbox.lock();
        let released=ses_carrier_cancel(&mut w.h,ticket).unwrap();
        if released>>32!=0 {drop(w.release((released>>32) as u32));}
        if released as u32!=0 {drop(w.extract::<CapabilityInfo>(released as u32,false));}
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
        // K reset the entire mailbox. Only the new header survives.
        let used=usize::try_from(w.h[2]).unwrap();
        w.payloads=Vec::new();
        w.h.truncate(used);
        w.h.shrink_to_fit();
        w.observe();
        drop(w);
        self.carried.running=None;
        self.carried.failure=None;
        #[cfg(test)]
        {
            self.carried.probe.clear();
            self.carried.work.visit(n as usize);
        }
        let _=n;
    }

''')
    s=replace(s,"pub fn built()", "/// The app-source carriers",Path("oracle/adapter/builder.rs").read_text()+"\n")
    s=s.replace("    owned: bool,","").replace("            owned: false,","")
    s=s.replace("        self.owned = true;","")
    s=s.replace("        self.owned\n","        ses_carrier_owned(self.carried.inbox.lock().flags).unwrap()\n")
    s=replace(s,"        Self {\n            process,","    }\n}",'''        Self::links(registered(process),None,Some(crate::origin::start),Some(crate::origin::PreparedCollection::compile_in),None)
''')
    s=replace(s,"        Self {\n            process,","    /// Link the writer",'''        Self::links(registered(process),Some(module),None,None,None)
    }

    fn links(process:Carrying,module:Option<ModuleFactory>,
        origin:Option<crate::origin::ProcessLink>,
        prepare_collection:Option<crate::origin::PrepareLink>,
        collection:Option<crate::origin::ModuleLink>)->Self {
        let bits=ses_carrier_links(module.is_some(),collection.is_some()).unwrap();
        Self {
            process,
            select_startup: if bits&1!=0 {select_startup} else {|_| Ok(start_process)},
            origin: origin.filter(|_| bits&2!=0),
            prepare_collection: prepare_collection.filter(|_| bits&4!=0),
            module:module.filter(|_| bits&8!=0),
            collection: collection.filter(|_| bits&16!=0),
        }
    }

''')
    s=replace(s,"        self.origin = Some","    }\n}",'''        Self::links(self.process,self.module,Some(crate::origin::start),Some(crate::origin::PreparedCollection::compile_in),Some(crate::origin::start_module))
''')
    s=s.replace("with_collection_module(mut self)","with_collection_module(self)")
    s=replace(s,'    if !exists("app.ts")', '\n}\n\nfn start_module','''    if ses_carrier_select(0,exists("app.ts")?).unwrap()==2 {
        return Ok(start_process);
    }
    match ses_carrier_select(1,exists("data/Cargo.toml")?).unwrap() {
        3=>Err(message(3,"","","")),
        4=>Ok(start_module),
        _=>unreachable!(),
    }''')
    s=replace(s,"fn start_module(","pub(crate) fn module_carrier(",Path("oracle/adapter/launch.rs").read_text()+"\n")
    s=replace(s,"pub(crate) fn inline_ibex_carrier(","pub(crate) type Hostless",Path("oracle/adapter/inline.rs").read_text()+"\n")
    s=replace(s,"pub(crate) fn module_carrier(","pub(crate) fn arm_session(",Path("oracle/adapter/module.rs").read_text()+"\n")
    s=s.replace('format!("{name}: {why}")','message(0,name,&why.to_string(),"")')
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
