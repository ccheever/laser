#[derive(Default)]
struct Switch(bool);
impl Switch { fn enabled(&self)->bool {self.0} }
#[derive(Default)]
struct Facts {
    cold_region:Option<()>,drawings:Switch,media:Switch,modules:Switch,tx_split:bool,release_single_session:bool
}
mod exact_plan {
    #[derive(PartialEq)]
    pub enum EventKind {Navigate}
    #[derive(PartialEq)]
    pub enum MutationMode {Newest, Queue, Parallel}
    pub struct Range {pub start:u32,pub len:u32}
    pub struct MutationsRow {pub mode:MutationMode,pub refreshes:Range}
    pub struct Id(pub u32);
    pub struct Refresh {pub resource:Id}
}
struct Mutation {mode:exact_plan::MutationMode}
#[derive(Default)]
struct Plan {
    mutation_refreshes:Vec<exact_plan::Refresh>,full:String, routes:Vec<Route>,handlers:Vec<Handler>,fetches:Vec<()>,expanded:bool,
    facts:Facts, visit:bool, window:bool,nodes:Vec<()>,mutations:Vec<Mutation>,timers:Vec<()>,
    resources:Vec<()>,module_events:Vec<()>,tools:Vec<()>,sequences:Vec<()>
}
struct Route {name:&'static str,pattern:&'static str,parent:Option<u32>,notfound:bool}
struct Handler { event:exact_plan::EventKind }
impl Plan {fn str(&self,s:&'static str)->&'static str{s}}
mod commands {pub(super) fn enabled(_:&super::Plan)->bool{false}}
mod routes {
    pub(super) fn prelude(_:&super::Plan,_:bool,_:bool)->String{"pre;".into()}
    pub(super) fn href_helper(_:&super::Plan)->Result<String,String>{Ok("function routeHref(){}".into())}
    pub(super) fn session(p:&super::Plan,_:bool,_:bool,_:bool,_:(bool,bool))->Result<String,String>{Ok(p.full.clone())}
    pub(super) fn expanded(p:&super::Plan)->bool{p.expanded}
    pub(super) fn visit_state(p:&super::Plan)->bool{p.visit}}
mod window_mode {pub(super) fn enabled(p:&super::Plan)->bool{p.window}}
mod control {
    pub struct Hooks;
    impl Hooks {pub fn finish_adoption(&self,_:&mut String,_:bool,_:&str){}}
}
struct ActivationCache;
struct Census {
    development:bool, paint:Option<()>, edit_scripts:Option<()>, sites:Vec<()>,
    embed:Option<()>, fragment:Option<()>
}
type TxRouteFacts=u32;
fn cache_vectors(){
    for mask in [0,1,2,4,8,16,32,64,127] {
        let flags:[bool;7]=std::array::from_fn(|i|mask&(1<<i)!=0);
        let [development,paint,edits,sites,embed,fragment,cold]=flags;
        let census=Census{development,paint:paint.then_some(()),edit_scripts:edits.then_some(()),
            sites:vec![();sites as usize],embed:embed.then_some(()),fragment:fragment.then_some(())};
        let mut p=Plan::default();
        p.facts.cold_region=cold.then_some(());
        let answer=ActivationCache::eligible(&p,&census);
        println!("{}",serde_json::json!(["cache_gate","",flags,answer,"","",""]));
    }
    // Zero is absent. An empty mapping and the same arm with different
    // selections are distinct. Reconstruct the map before every probe.
    let mut cache=TxRouteCache::default();
    let mut trace=Vec::new();
    let mut answers=Vec::new();
    for (i,(split,key)) in [(false,0),(true,0),(true,1),(true,2),(true,3),(false,2),
                            (true,2),(false,0),(true,1),(false,2),(true,3),(true,0)].into_iter().enumerate(){
        let arms=match key {0=>None,1=>Some(BTreeMap::new()),n=>Some(BTreeMap::from([(7,n)]))};
        let candidate=i as u32+1;
        let mut called=false;
        let handle=cache.get_or_compute(split,arms.as_ref(),||{called=true;candidate});
        trace.push((split,key,candidate));
        answers.push((handle,called,cache.by_arms.len()));
    }
    println!("{}",serde_json::json!(["route_cache","",trace,answers,"","",""]));
}
fn writer_vectors(){
    cache_vectors();
    use exact_plan::{MutationsRow,MutationMode,Range,Refresh,Id};
    for i in 0..4 {
        let mut p=Plan::default();
        p.facts.tx_split=true;
        p.mutations.push(Mutation{mode:MutationMode::Newest});
        p.mutation_refreshes=vec![Refresh{resource:Id(10)},Refresh{resource:Id(0)}];
        let mode=match i{2=>MutationMode::Queue,3=>MutationMode::Parallel,_=>MutationMode::Newest};
        let r=MutationsRow{mode,refreshes:Range{start:0,len:if i==1{0}else{2}}};
        let mut q=Plan::default();
        q.facts.tx_split=true;
        if i>0 { q.mutations.push(Mutation{mode:if i==1 { MutationMode::Newest } else { MutationMode::Queue }}); }
        if i==3 { q.resources.push(()); }
        let flags=[q.mutations.is_empty(),newest_only_no_resources(&q,false),no_resources(&q,false)];
        println!("{}",serde_json::json!(["apply","",flags,apply_write(&q,false),"","",""]));
        let output=mutation_row(&p,i!=0,&r,42,"null","v");
        println!("{}",serde_json::json!(["row","",[i],output,"","",""]));
        if i<2 {
            let mut boot=String::new();
            emit_cold_boot(&mut boot,&control::Hooks,false,i==1);
            println!("{}",serde_json::json!(["boot","",[i],boot,"","",""]));
        }
    }

    for i in 0..4 {
        let raw="xconst scopeKey='abc';y";
        let mut p=Plan::default();
        p.expanded=i&1!=0;
        p.routes=vec![Route{name:"A",pattern:"/",parent:None,notfound:false},
            Route{name:"B",pattern:if i&2!=0{"/:x"}else{"/b"},parent:None,notfound:false}];
        println!("{}",serde_json::json!(["core",raw,[i&1,i&2],cold_nav_core(&p,raw).unwrap(),"","","\"A\"\"B\""]));
        if i<2 {
            if i==1{p.handlers.push(Handler{event:exact_plan::EventKind::Navigate})}
            println!("{}",serde_json::json!(["intercept","",[i],cold_nav_intercept(&p).unwrap(),"","",""]));
        }
    }
    let terms=["const scopeKey=","function routeMove(","let nav=","function writeRecord(","const routeAddress=",
        "function stamp(","try{const d=routeURL(","function routeFocus(","function routeCommit(){",
        "navigation.addEventListener('currententrychange',(","});addEventListener('pageshow'"];
    let input=terms.join(";");
    for pos in 0..=terms.len()+1 {
        let mut p=Plan::default();
        p.full=if pos<terms.len(){input.replace(terms[pos],"_")}else if pos==terms.len(){input.clone()}
            else{input.replace("let nav=","let nav=0;const requests=new Map();foreign,fresh={}").replace("const routeAddress=","const start=current(),")
                .replace("try{const","try{\n  const")+"function routeScrollRestore(){routeMove();}function routeGates(){forced.clear();}"};
        let answer=build_nav_module(&p);
        let mut flags=vec![];
        if pos<terms.len(){assert!(answer.is_err());flags.push(-4-pos as i32)}
        println!("{}",serde_json::json!(["module",p.full,flags,answer.unwrap_or_else(|e|e),"","",""]));
    }

    for s in ["","<p data-k=\"n0\">","<p data-k=\"n9\" data-k=\"n12\" data-k=\"n\" data-k=\"n2",
        "é<div title=' data-k=\"n12\"' data-k=\"n1\"> data-k=\"n2\"",
        "<x data-k=\"n123x\" data-k=\"n09\"><i data-k=\"n12\">","<x data-k=\"n3",
        &format!("a{EARLY_RECORDER_HEAD}x{EARLY_RECORDER_TAIL}b"),EARLY_RECORDER_HEAD,
        &format!("{EARLY_RECORDER_TAIL}{EARLY_RECORDER_HEAD}"),
        &format!("{EARLY_RECORDER_TAIL}{EARLY_RECORDER_HEAD}x{EARLY_RECORDER_TAIL}after"),
        &format!("{EARLY_RECORDER_TAIL}!{EARLY_RECORDER_HEAD}"),
        &format!("{EARLY_RECORDER_HEAD}{EARLY_RECORDER_TAIL}{EARLY_RECORDER_HEAD}{EARLY_RECORDER_TAIL}"),
        "<p fake-k=\"n12\">","<p data-k=\"n","<p data-k=\"n1\">"]{
        println!("{}",serde_json::json!(["prefix",s,[],strip_cold_data_k(&strip_early_recorder(s)),"","",""]));
    }
    let plan=Plan::default();
    let raw=format!("const regionViews=new Map();const r=document.currentScript.parentElement;document.currentScript.remove();coldPatch=true;{LOAD_REGION_ORIG}function regionRunLink(){{}}function regionEntryChange(){{}}routeURL(routeAddress(),true),routeAddress(),x===routeAddress()");
    for (i,f) in [[1,0,0,0],[1,1,0,0],[1,0,1,0],[1,0,0,1],[0,0,0,0],[1,0,0,0],[1,0,0,0],[1,0,0,0],[1,0,0,1],[1,0,0,1],[1,0,0,0],[1,0,0,0],[1,0,0,0],[1,0,0,0]].into_iter().enumerate(){
        let body=match i{
            10|11=>format!("{raw}{}",verified_script().repeat(i-9)),
            5=>raw.replace("regionRunLink","x"),6=>format!("{raw}document.currentScript"),
            7=>format!("{raw}r._focus"),8|9=>format!("{raw}{}"," ".repeat(15991+i-raw.len())),
            _=>raw.clone()
        };
        let html=if i==12 {format!("<script>(()=>{{{body}}})();</script>tail")}
            else if i==13 {format!("{}<script>(()=>{{{body}}})();</script>tail","p".repeat(513))}
            else {format!("<head></head><p data-k=\"n42\"><script>(()=>{{{body}}})();</script>tail")};
        let doc=TxDoc{url:String::new(),file:String::new(),route_name:String::new(),
            has_inline_tabs:f[1]!=0,has_reactive_each:f[2]!=0,has_cold_handlers:f[3]!=0};
        let mut files=BTreeMap::new();
        let answer=maybe_defer_boot(&plan,f[0]!=0,&doc,&html,&BTreeMap::from([("/x".into(),"sri".into())]),&mut files).unwrap();
        let (out,path,sri,boot)=match answer{
            None=>("", "", "", ""),
            Some(ref v)=>(v.html.as_str(),v.boot_path.as_str(),v.integrity.values().next().unwrap().as_str(),std::str::from_utf8(&files[&v.boot_path]).unwrap())
        };
        if i>=10 {assert!(!path.is_empty());}
        if i==10||i==11 {assert_eq!(boot.matches(&verified_script()).count(),i-10);}
        println!("{}",serde_json::json!(["wake",html,f,out,path,sri,boot]));
    }
    let listeners="function routeInput(raw){}navigation.addEventListener('navigate',event=>{});navigation.addEventListener('currententrychange',({navigationType})=>{});";
    for (i,s) in ["","document.currentScript","let nav={a:routeAddress()};if(start.router","!startupBoundary(activate))activate();",&raw,"function routeInput(",listeners,&listeners.repeat(2),"!startupBoundary(activate))activate();"].into_iter().enumerate(){
        let f=[i==3||i==8,i==3||i==4||i==8,i%2==1];
        let kept=if i==8{Some("abc")}else{None};
        let (out,path,sri)=match build_wrap_payload(s,f[0],f[1],kept,f[2]){
            None=>Default::default(),
            Some(BuiltWrap::Inline{door_body})=>(door_body,String::new(),String::new()),
            Some(BuiltWrap::External{boot_path,sri,js_bytes})=>(String::from_utf8(js_bytes).unwrap(),boot_path,sri)
        };
        println!("{}",serde_json::json!(["lazy",s,f,out,path,sri,kept.unwrap_or("")]));
    }
    for f in [[0,0,0],[100,79,0],[100,80,0],[79,81,1199],[80,88,0],[0,0,1200]]{
        println!("{}",serde_json::json!(["weight","",f,weight(vec![f[0],f[1]],vec![f[2],0]),"","",""]));
    }
    for i in 0..4 {
        let name=if i%2==0{"<head></head>"}else{"no head"};
        let body=if i<2{"x"}else{"let nav=routeShape({url:routeAddress()});if(start.router"};
        let html=format!("{name}<script>(()=>{{{body}}})();</script>tail");
        let (a,b,c,d)=find_main_iife_span(&html).unwrap();
        let nav=if i<2{None}else{Some("{url:initUrl}")};
        let answer=apply_external_wrap(&html,a,b,c,d,"p","hash",nav);
        println!("{}",serde_json::json!(["wrap",html,[b,c,usize::from(i>=2)],answer,"p","hash",""]));
    }
    for i in 0..8 {
        let f=[i&1!=0,i&2!=0,i&4!=0];
        let doc=TxDoc{url:String::new(),file:String::new(),route_name:"home".into(),
            has_inline_tabs:f[0],has_reactive_each:false,has_cold_handlers:false};
        let path=if i%3==0{"nav.js"}else{""};
        let html=format!("<style>.e{{}}.e1{{}}.eXX{{}}.eb-{{}}.e1{{}}</style>{TX_BOOT_MARK}{TX_VAL_MARK}{TX_VAL_MARK}{}",if i%2==0{",keep:1}"}else{""});
        let answer=region_writer(&html,&doc,(!path.is_empty()).then(||path.into()),f[2],f[1]);
        println!("{}",serde_json::json!(["region",html,f,answer,path,"",""]));
    }
    let all=include_str!(env!("RUNTIME"));
    for (i,s) in [all,all,all,"function adopt(parent,rows){const a='}';if(x){z()}}const saved=snapshot();putBack(saved);","function adopt(parent,rows){x='\\\'';","scan(true);scan(false);","",all].into_iter().enumerate(){
        let f:[usize;9]=[usize::from(i==2),usize::from(i!=7),1,usize::from(i!=7),1,0,0,if i==1{2}else{1},if i==7{48}else{47}];
        let mut p=Plan::default();
        p.facts.tx_split=f[3]!=0;p.facts.release_single_session=true;
        p.nodes.resize(f[8],());
        p.mutations.push(Mutation{mode:exact_plan::MutationMode::Newest});
        if f[7]==2{p.mutations.push(Mutation{mode:exact_plan::MutationMode::Queue})}
        let out=prune_dead_mutation_runtime(&p,f[0]!=0,f[1]!=0,true,s.into());
        println!("{}",serde_json::json!(["runtime",s,f,out,"","",""]));
    }
}
