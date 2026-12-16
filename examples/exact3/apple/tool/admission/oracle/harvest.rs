// A second copy of the original tests resolves calls through these recorders.
// All expected results come from the original admit module.
use super::{IosAdmissionRefusal, Plan, Path, NodesId};
mod loans { include!(concat!(env!("AT_WORK"),"/loans.rs")); }
use loans::*;
struct Domains;
impl Domains {
    fn new(_: &Plan)->Self {Self}
    fn ancestors(&mut self,p:&Plan,n:&exact_plan::NodesRow)->Vec<u32>{
        exact_apple_stamp::classify::ancestor_nodes(p,n.parent,n.arm).iter().map(|v|v.0).collect()
    }
    fn words(&mut self,p:&Plan,_:usize,b:&exact_plan::BindingsRow)->(bool,Vec<String>){
        let mut v=vec![];
        let ok=exact_core_plan::closed_string_words(p,b,|s|v.push(s.to_string()));
        (ok,v)
    }
}

fn presentation(p:&Plan)->bool {
    p.bindings.iter().any(|b|exact_core_plan::presentation::selects(&b))
}

fn emit(mode:&str,a:bool,b:bool,p:&Plan,log:&[u8],value:&[u8]){
    fn hex(v:&[u8])->String{v.iter().map(|x|format!("{x:02x}")).collect()}
    println!("ADMISSION {}",serde_json::json!([std::thread::current().name(),mode,a,b,
        hex(&plan_rows(p)),hex(log),hex(value),presentation(p)]));
}
fn menu(p:&Plan){
    let mut value=vec![];
    for id in super::bar_menu_nodes(p){put(&mut value,id.0)}
    emit("menu",false,false,p,&[],&value);
}

fn product_refusals(p:&Plan,canvas:bool,world:bool)->Vec<String>{
    let result=super::product_refusals(p,canvas,world);
    let mut host=Providers::new(p,Path::new(""));
    host.complete(7,(canvas||world) as u32);
    if canvas {host.complete(15,0);}
    let mut value=vec![];
    for s in &result {string(&mut value,Some(s))}
    emit("product",canvas,world,p,&host.log,&value);
    result
}

type Verdict=Result<(),Vec<IosAdmissionRefusal>>;
fn admit_ios_plan(p:&Plan,dir:&Path,origin:bool)->Verdict{
    record(p,dir,origin,true,"admit",super::admit_ios_plan(p,dir,origin))
}
fn check_ios_plan(p:&Plan,dir:&Path,origin:bool,links:bool)->Verdict{
    record(p,dir,origin,links,"check",super::check_ios_plan(p,dir,origin,links))
}
fn record(p:&Plan,dir:&Path,origin:bool,links:bool,mode:&str,result:Verdict)->Verdict{
    let mut host=Providers::new(p,dir);
    host.complete(1,0);
    if host.manifest.is_some(){
        host.complete(2,0);
        let tier=!origin && host.complete(3,0)[0]!=0;
        let world=host.manifest.as_ref().unwrap().json.get("worlds").and_then(|v|v.as_object()).is_some_and(|w|!w.is_empty());
        let canvas=!world && host.complete(4,0)[0]!=0;
        host.complete(5,(!origin&&!canvas&&!world) as u32);
        host.complete(6,canvas as u32+2*origin as u32);
        host.complete(7,(canvas||world) as u32);
        if p.nodes.iter().any(|n|n.node_type==exact_schema::NodeType::Svg as u8){host.complete(8,0);}
        host.complete(9,tier as u32+2*canvas as u32);
        if !origin {
            if host.complete(10,0).contains(&1){host.complete(11,0);}
            let controls=host.complete(12,canvas as u32);
            if p.router.is_some(){menu(p)}
            if links {
                let q=host.complete(13,0);
                let images=q[..2].contains(&1);
                let scene=q[2..6].contains(&1);
                let hints=scene||controls.contains(&1)||presentation(p)||q[6..].contains(&1);
                host.complete(14,images as u32+2*tier as u32+4*hints as u32+8*scene as u32);
            }
        }
    }
    let mut value=vec![];
    if let Err(rs)=&result{
        for r in rs{
            string(&mut value,r.key.as_deref());
            string(&mut value,Some(&r.message));
            string(&mut value,r.guidance.as_deref());
            put(&mut value,r.binding.map_or(NONE,|id|id.0));
            put(&mut value,size(r.nodes.len()));
            for id in &r.nodes {put(&mut value,id.0)}
        }
    }
    emit(mode,origin,links,p,&host.log,&value);
    result
}

mod originals {
    include!("admit_tests.rs");
    #[test]
    fn default_range_plan(){
        // This unit test only calls core-plan. Also exercise admission on its input.
        let src=include_str!("admit_tests.rs").split_once("fn range_with_default_bounds").unwrap().1;
        let literal=src.split_once("compile_ios_plan(").unwrap().1.split_once(",\n").unwrap().0;
        let s:String=serde_json::from_str(literal.trim()).unwrap();
        let (dir,p)=compile_ios_plan(&s);
        let _=admit_ios_plan(&p,dir.path(),false);
    }
    #[test]
    fn boundaries(){
        let mut seed=43213u32;
        for _ in 0..16 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let v=format!("{:02}:{:02}",(seed>>8)%27,seed%65);
            let (dir,p)=compile_ios_plan(&format!("component App:\n  view:\n    input type=\"time\" value=\"{v}\" aria-label=\"Time\"\n"));
            let _=check_ios_plan(&p,dir.path(),false,false);
        }
        for role in ["region","article","combobox","status","slider","menu","menuitem","switch","alertdialog","doc-noteref","table"] {
            let (dir,p)=compile_ios_plan(&format!("component App:\n  view:\n    main:\n      row role=\"{role}\" aria-label=\"Choice\":\n        text \"A\"\n      row role=\"{role}\" aria-label=\"Choice\":\n        text \"B\"\n"));
            let _=check_ios_plan(&p,dir.path(),false,false);
        }
        let (_dir,p)=compile_ios_plan("component App:\n  view:\n    text \"Welcome\"\n");
        let stable=Path::new("target/admission-manifest");
        fs::create_dir_all(stable).unwrap();
        for data in [r#"{"app":{"id":"org.exact.test","name":"Test"},"apple":{"haptics":{"tap":"missing.ahap"}}}"#,r#"{"app":{"id":"org.exact.test","name":"Test"},"worlds":{"x":"world"}}"#,r#"{"app":{"id":"org.exact.test","name":"Test"},"worlds":{}}"#,r#"{"app":{"id":"org.exact.test","name":"Test"},"worlds":["x"]}"#,"{"] {
            fs::write(stable.join("app.json"),data).unwrap();
            let _=admit_ios_plan(&p,stable,false);
        }
        let _=product_refusals(&p,false,true);
        for source in [
            "component App:\n  view:\n    progress value=0.5 aria-label=\"Loading\"\n",
            "component App:\n  view:\n    progress aria-label=\"Loading\"\n",
            "component App:\n  view:\n    text \"Hello\" corner-shape=\"bevel\"\n",
            "component App:\n  view:\n    text \"Hello\" overflow-wrap=\"anywhere\"\n",
            "component App:\n  action copy:\n    copyText(\"diary entry\")\n  view:\n    button \"Copy\" press=copy\n",
        ] {
            let (_dir,plan)=compile_ios_plan(source);
            fs::write(stable.join("app.json"),r#"{"app":{"id":"org.example.diary","name":"Diary"},"grants":["clipboard.read"]}"#).unwrap();
            let _=admit_ios_plan(&plan,stable,false);
            let _=check_ios_plan(&plan,stable,true,false);
        }
        for element in ["input type=\"file\" aria-label=\"File\"", "canvas", "svg width=40 height=40 viewBox=\"0 0 100 100\":\n        path d=\"M0 0 L1 1\""] {
            let (dir,plan)=compile_ios_plan(&format!("component App:\n  view:\n    main:\n      {element}\n"));
            for canvas in [false,true] { let _=product_refusals(&plan,canvas,false); }
            let _=admit_ios_plan(&plan,dir.path(),false);
        }
    }
}

#[test]
fn sites(){
    use exact_core_plan::AdmissionSite;
    for ids in [vec![],vec![3],vec![5,2,3,2,0,5],vec![u32::MAX,0,1,u32::MAX]] {
        for binding in [None,Some(exact_plan::BindingsId(0)),Some(exact_plan::BindingsId(42))] {
            let r=IosAdmissionRefusal{key:None,message:String::new(),guidance:None,nodes:ids.iter().copied().map(NodesId).collect(),binding};
            let mut output=vec![];
            for site in r.sites(){
                match site {
                    AdmissionSite::Node(n)=>output.extend([n.0,NONE]),
                    AdmissionSite::NodeBinding(n,b)=>output.extend([n.0,b.0]),
                    _=>panic!()
                }
            }
            println!("SITES {}",serde_json::json!([ids,binding.map_or(NONE,|v|v.0),output]));
        }
    }
}
