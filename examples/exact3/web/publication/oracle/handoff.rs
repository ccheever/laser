
struct Census { embed: Option<EmbedBuild>, ink_order: &'static str, app_id: Option<String> }
struct Options { fragment: Option<String> }

fn main() {
    session::run();
    for i in 0u32..1_000_000 {
        let s=format!("{i:x}{}", ["é","\"<&'","🌉","\0","\n","</style>","\\"," "][(i%8) as usize]);
        notes(i,&s);
        admission::run(i,&s);
        let mut page=Page::default();
        page.head.title=(i&1!=0).then(||if i%7==0 { String::new() } else {s.clone()});
        page.head.description=(i&2!=0).then(||s.clone());
        page.request_head.preconnect=s.clone();
        page.host_head=s.clone();
        if i&4!=0 { page.request_head.html="<launch>".into(); }
        if i&8!=0 { page.root_mode=s.clone(); }
        if i&16!=0 { page.shape_data=format!("<s>{s}</script>"); }
        if i&32!=0 { page.activation=format!("<script>(()=>{{{s}}})();</script>"); }
        page.html=format!("{s}{}{}",page.shape_data,page.activation);
        page.press_haptic=i&64!=0;
        page.hero_preloads=vec![s.clone();(i%4) as usize];
        let plan=Plan{router:(i&1!=0).then_some(()),routes:vec![Route{name:"é",pattern:"/",parent:None}]};
        let options=Options{fragment:(i%3==1).then(||"app".to_owned())};
        let census=Census{embed:(i%3==2).then(||EmbedBuild{
            history:[HistoryMode::Document,HistoryMode::Memory,HistoryMode::Hash][(i/3%3) as usize],
            custom_element:(i&2!=0).then(||"x-tag".to_owned())}),ink_order:"<order>",
            app_id:(i&8!=0).then(||s.clone())};
        let (title,lang,viewport_meta)=("A & B",s.as_str(),",app");
        let viewport=if i&128!=0 {"<paint>"} else {""};
        let editable_sheet=i&256!=0;
        let scheme=(i&512!=0).then_some("dark");
        let mode_css=if i&4!=0 {"body{}"} else {""};
        let (root_css,layout_css)=(s.clone(),s.clone());
        let actual=page_bytes(&plan,&page,title,lang,census.ink_order,&root_css,viewport_meta,
            viewport,editable_sheet,options.fragment.as_deref(),scheme,mode_css,&layout_css,
            census.embed.as_ref(),census.app_id.as_deref());
        /* stock page */
        assert_eq!(actual,html,"page {i}");
    }
    println!("{}",1_000_000);
}

mod session {
    use super::publication;
    type PathBuf=usize;
    type Build=publication::WebBuild;
    fn publication_options(o:&Build)->Build{*o}
    struct Envelope { exit_code:i32 }
    #[derive(Clone,Copy)]
    enum Measure { ExactBrotli, RawOnly }
    mod contract {
        #[derive(Default)]
        pub struct CompileSession { pub current:u32, pub passed:bool, pub seen:u32 }
        impl CompileSession {
            pub fn observe_source_paths<T>(&mut self,f:impl FnOnce(&mut Self)->T)->(T,Vec<usize>){
                (f(self),vec![17])
            }
        }
    }
    include!("adapter/cache.rs");
    fn build_cached(_: &Build, compiler:&mut contract::CompileSession,measure:Measure,
        assets:&mut Option<std::sync::Arc<crate::assets::Cache>>) -> Envelope {
        compiler.seen=**assets.as_ref().unwrap_or(&Default::default());
        *assets=Some(std::sync::Arc::new(compiler.current));
        Envelope{exit_code:if compiler.passed && measure as u32==1 {0} else {1}}
    }
    // Supply the same completion to the original and mixed wrappers.
    mod stock {
        use super::*;
        /* original session */
        #[derive(Default)]
        struct Census {asset_cache:Option<std::sync::Arc<crate::assets::Cache>>}
        fn build_cached(options:&Build, session:&mut contract::CompileSession, measure:Measure,
            assets:&mut std::sync::Arc<crate::assets::Cache>)->Envelope {
            let mut census=Census::default();
            /* take */
            let result=super::build_cached(options,session,measure,&mut census.asset_cache);
            /* restore */
            result
        }
        pub fn step(dev:&mut DevSession, options:&Build,i:u32)->(u32,u32,bool,bool) {
            dev.compiler.current=i;
            dev.compiler.passed=i%3!=0;
            let (result,paths)=if i%2!=0 {dev.build_observed(options)}
                else {(build_dev(options,dev),Vec::new())};
            (dev.compiler.seen,*dev.assets,!paths.is_empty(),result.exit_code==0)
        }
    }
    pub fn run() {
        let mut reference=stock::DevSession::default();
        let mut dev=DevSession::default();
        let options=Build{app:1,destination:2,development:1,fragment:0};
        for i in 1..=1_000_000 {
            dev.compiler.current=i;
            dev.compiler.passed=i%3!=0;
            let (result,paths)=if i%2!=0 {dev.build_observed(&options)}
                else {(build_dev(&options,&mut dev),Vec::new())};
            assert_eq!((dev.compiler.seen,dev.assets.as_deref().copied().unwrap_or_default(),
                !paths.is_empty(),result.exit_code==0),stock::step(&mut reference,&options,i));
        }
    }
}
mod assets { pub type Cache=u32; }

struct Finding<'a> { id: &'a str, message: &'a str }
struct Prepared<'a> { warnings: Vec<Finding<'a>>, layout_warnings: Vec<&'a str> }
struct Outcome { text:String }
mod app_data { pub mod types {
    pub struct Id { pub name:&'static str }
    pub const SKIPPED:Id=Id{name:/* skipped id */};
} }
include!("adapter/notes.rs");
fn notes(i:u32, s:&str) {
    let skipped=app_data::types::SKIPPED.name;
    let prepared=Prepared {
        warnings:(0..i%5).map(|j|Finding{id:if j&1==0 {skipped} else {"web.ts-check-skipped!"},message:s}).collect(),
        layout_warnings:vec![s;(i%3) as usize],
    };
    let control=if i%2==0 {"<control>"} else {""};
    let mut outcome=Outcome{text:s.to_string()};
    let actual=publication_notes(&outcome.text,prepared.warnings.iter().map(|w|(w.id,w.message)),
        control,prepared.layout_warnings.iter().copied());
    /* stock findings */
    outcome.text+=control;
    /* stock layout */
    assert_eq!(actual,outcome.text);
}

mod admission {
    use super::{EmbedBuild,HistoryMode,publication,render};
    struct Build{fragment:Option<String>,development:bool}
    #[derive(Debug, PartialEq)]
    enum Envelope{ Usage(String), Call(bool,u32,u32,u32,Option<String>,u32) }
    mod build_record { pub struct Recording<'a>(pub &'a str); }
    mod census { #[derive(Default)] pub struct Census { pub embed:Option<super::EmbedBuild> } }
    #[derive(Clone,Copy)] enum ColdEntries {Automatic, Full, CompareDeferred}
    mod drawing { #[derive(Clone,Copy)] pub enum Transport {Worker,PageTrial} }
    fn usage(s:impl Into<String>)->Envelope { Envelope::Usage(s.into()) }
    fn build_for(_: &Build, recording:Option<&build_record::Recording<'_>>, cold:ColdEntries,
        transport:drawing::Transport, measure:crate::Measure,c:&mut census::Census)->Envelope{
        let e=c.embed.as_ref().unwrap();
        Envelope::Call(recording.is_some(),cold as u32,transport as u32,measure as u32,e.custom_element.clone(),e.history as u32)
    }
    mod stock { use super::*; include!(env!("PRIVATE_TAG")); /* stock embed */ }
    mod mixed { use super::*; /* mixed embed */ }
    pub fn run(i:u32,s:&str) {
        let o=Build{fragment:(i%5==0).then(String::new),development:i&8==0};
        let embed=EmbedBuild{custom_element:match i%4 {
            0=>None,1=>Some("a-b".to_owned()),2=>Some(s.to_string()),_=>Some(String::new())},
            history:[HistoryMode::Document,HistoryMode::Memory,HistoryMode::Hash][(i%3) as usize]};
        let r=build_record::Recording(s);
        let recording=(i&16!=0).then_some(&r);
        assert_eq!(mixed::build_recorded_embed(&o,&embed,recording),stock::build_recorded_embed(&o,&embed,recording));
    }
}
#[derive(Clone,Copy)] enum Measure {ExactBrotli,RawOnly}
