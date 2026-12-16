#[allow(dead_code)]
mod paint_requests {
    use std::sync::atomic::{AtomicU8,Ordering};
    /*PERMIT*/
    pub fn permit(state:u8) -> Permit { Permit(AtomicU8::new(state)) }
}

#[allow(dead_code)]
mod reference {
    use std::path::Path;
    use std::collections::HashMap;
    type Revisions = ();
    type Said = u32;
    trait InverseInputs {}
    impl InverseInputs for () {}
    struct Refused(u32,String);
    enum Code { Malformed }
    impl Refused {
        fn new(_: Code, text: &str) -> Self { Self(3,text.into()) }
    }
    mod ids {
        pub const SESSION_NOTHING_TO_UNDO:u32=1;
        pub const SESSION_EXPECTATION:u32=2;
        pub const SESSION_SOURCE_MOVED:u32=4;
    }
    struct Diagnostic(u32,String);
    impl Diagnostic {
        fn new(code:u32,text:String) -> Self { Self(code,text) }
        fn lost(self,_:&str) -> Self { self }
        fn fix(self,_:Fix) -> Self { self }
    }
    struct Fix;
    enum Applicability { None }
    impl Fix {
        fn command<const N:usize>(_:&str,_:Applicability,_:[&str;N])->Self { Fix }
    }
    mod style {
        use super::*;
        pub(super) fn edit_refused(_:Revisions,d:Diagnostic)->Result<Said,Refused>{
            Err(Refused(d.0,d.1))
        }
    }

    mod exact_session_host {
        use super::*;
        pub(super) struct About {
            pub host:String, pub design:String, pub platform:Option<()>, pub refuses:Vec<()>
        }
        impl About {
            pub(super) fn refusal(&self,_:&str)->Diagnostic { Diagnostic(1,String::new()) }
        }
        pub fn revision(dir:&str)->Result<&str,String>{Ok(dir)}
        pub fn superseded_edit(_:(),_:&str)->u32 {2}
    }
    enum Launched { InPlace(()), Other }
    impl Launched {
        fn about(&self)->exact_session_host::About {
            exact_session_host::About{host:String::new(),design:String::new(),platform:None,refuses:vec![]}
        }
    }
    struct Held { host:Launched, at:Revisions, journal:Vec<()>, edits:Vec<Accepted> }
    struct Running { held:HashMap<String,Held>, app:Option<std::path::PathBuf>, sent:usize }
    struct Accepted { head:Option<usize>, id:String, source:Option<UndoEdit> }
    enum UndoEdit { Splice(Saved), Barrier }
    struct Saved { splice:Forward }
    struct Forward { start:usize, file:String, written:Length }
    struct Length(usize);
    impl Length { fn len(&self)->usize {self.0} }

    /*REFUSALS*/
    impl Running {
        /*ROUTE*/
    }
    impl Held {
        // The entry into the editor is the observable success of routing.
        fn undo(&mut self,_:&str,_:&Path,_:Option<&str>,_:&mut impl InverseInputs)->Result<Said,Refused>{Ok(4)}
        fn available(&self)->Result<(),Refused>{Ok(())}
        fn check(&self,name:&str,expect:Option<&str>)->Result<Said,Refused>{
            /*EXPECT*/
            Ok(0)
        }
    }
    fn host(place:bool)->Held {
        Held{host:if place {Launched::InPlace(())} else {Launched::Other}, at:(),journal:vec![],edits:vec![]}
    }
    pub fn route(name:&str,held:bool,place:bool,app:bool)->u32 {
        let mut running=Running{held:HashMap::new(),app:app.then(||"app".into()),sent:0};
        if held {running.held.insert(name.to_owned(),host(place));}
        match running.undo_with(name,None,&mut ()) {
            Err(Refused(ids::SESSION_NOTHING_TO_UNDO,text)) if !text.is_empty()=>2,
            Err(e)=>e.0, Ok(tag)=>tag
        }
    }
    fn check(name:&str,splice:bool,expected:Option<&str>,id:&str,file:&str,start:usize,end:usize)
        ->Result<Said,Refused>{
        let mut held=host(true);
        let forward=Forward{start,file:file.into(),written:Length(end-start)};
        let source=if splice {UndoEdit::Splice(Saved{splice:forward})} else {UndoEdit::Barrier};
        held.edits.push(Accepted{head:Some(0),id:id.into(),source:Some(source)});
        held.check(name,expected)
    }
    pub fn expect(splice:bool,expected:Option<&str>,id:&str)->u32 {
        check("",splice,expected,id,"",0,0).unwrap_or_else(|e|e.0)
    }

    struct Carrier<'a>{design:&'a str}
    impl Carrier<'_>{fn about(&self)->&Self {self}}
    pub(crate) mod edit { pub enum Refusal {Compile(String)} }
    struct Page {at:()}
    impl Page {
        fn revision(&self,dir:&str,carrier:Carrier,permit:Option<&crate::paint_requests::Permit>)->Result<u32,()>{
            let malformed=|_:String| ();
            let refused=|_:(),_:edit::Refusal,_:Option<()>|Err(());
            let json=|x| Ok::<u32,()>(x);
            #[allow(non_snake_case)] mod Said { #[allow(non_snake_case)] pub fn Host(v:u32)->u32 { v } }
            /*REVISION*/
            Ok(0)
        }
    }
    pub fn revision(current:&str,published:&str,state:u8)->u32 {
        let permit=crate::paint_requests::permit(state);
        Page{at:()}.revision(current,Carrier{design:published},Some(&permit)).unwrap_or(1)
    }

    struct Answered(String);
    impl std::fmt::Debug for Answered {
        fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result { f.write_str(&self.0) }
    }
    fn protocol_error(s:String)->Diagnostic { Diagnostic(0,s) }
    /*PROTOCOL*/
    pub fn message(kind:u32,a:&str,b:&str,detail:Option<&str>,start:usize,end:usize)->String {
        match kind {
            1 => nothing_to_undo((),a).unwrap_err().1,
            2 => check(a,false,None,"","",0,0).unwrap_err().1,
            3 => check("",true,Some(&(a.to_owned()+"!")),a,b,start,end).unwrap_err().1,
            4 => source_moved((),a,b,detail).unwrap_err().1,
            5 => protocol_refusal(a,&Answered(b.into())).1,
            6 => { let name=a; /*STAGE*/ }
            7 => { let why=a; /*REPLAY*/ }
            8 => {
                let error=a.to_owned();
                let restore=detail.map_or(Ok(()),Err);
                /*RESTORE*/
            }
            _ => unreachable!(),
        }
    }
}
use reference::edit;
