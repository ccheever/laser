use exact_plan::{Value,TypeKind,launch_set::Launch as Term};
use exact_static_web::sanitize;
use serde_json::json;
use std::collections::BTreeMap;
include!("reference.rs");
include!("terms_ref.rs");
include!("grammar.rs");
mod k {include!("adapter.rs");}
mod adapter {
    use super::{Term,TypeKind,Value,k,requests::Transport};
    include!("driver.rs");
}
static SKIP:std::sync::OnceLock<String>=std::sync::OnceLock::new();
fn skip(name:&str)->bool {SKIP.get().is_some_and(|key|key==name)}
const WIRE:&str="/*request.factory*//*request.encode*//*request.transport*//*request.startup*//*request.grant*//*request.send*//*request.decode*/entry.controller/*request.retire*/.abort();entry.controller/*request.retire*/.abort();";
// Compare the folded tree by its tagged representation. A NaN literal
// would make Rust PartialEq reject even an unchanged clone of the input.
fn folded((tree,value):(Term,Option<Value>))->(Vec<u32>,Vec<u8>,Option<Value>) {
    let mut packet=Terms::default();
    packet.encode(&tree);
    (packet.words,packet.text,value)
}
fn main(){
    // Test the actual Rust retry path's arithmetic without a huge allocation.
    let max=u32::MAX as usize;
    assert_eq!(k::next_size(0),Some(1));
    assert_eq!(k::next_size(max/2),Some(max-1));
    assert_eq!(k::next_size(max/2+1),Some(max));
    assert_eq!(k::next_size(max),None);
    for scale in [3,12] {
        assert_eq!(k::loan_size(max/scale,scale),max/scale*scale);
        assert_eq!(k::loan_size(max/scale+1,scale),max);
    }
    let fault=std::env::args().nth(1);
    let count=if let Some(key)=fault {SKIP.set(key).unwrap();512} else {1_000_000};
    let mut seed=1212u32;
    let mut counts=BTreeMap::new();
    let mut dst=vec![0;131072];
    let mut spans=vec![0;131072];
    let ws=[""," ","\t","\r\n","\u{85}","\u{2003}","\u{b}","\u{3000}"];
    let prefixes=["/","\\","//","\\/"," /","https:","?","/a\\b?\\q#","",":","/:","/:x/:x/:"];
    let mut raw=String::new();
    let mut special=vec![];
    for i in 0..count {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let f=seed;
        let bit=|m:u32| f&m!=0;
        let piece=ws[(f>>29) as usize];
        raw.clear();
        raw.push_str(prefixes[((f>>13) as usize)%prefixes.len()]);
        if i%65536==0 {raw.push_str(&"a".repeat(32768))}
        if bit(256){raw.push_str(&format!("{f:x}"));}
        raw.push(char::from(i as u8));
        raw.push_str(piece);
        if bit(512){raw.push_str("/雪#💡")}
        if i%31==0{raw.clear()}
        macro_rules! check {
            ($op:literal,$input:expr,$got:expr,$want:expr)=>{{
                match ($got,$want) { (got,want)=>{
                if got!=want {
                    println!("mismatch {} i={i} seed={seed} input={:?} K={got:?} Rust={want:?}",$op,$input);
                    std::process::exit(1)
                }
                }} *counts.entry($op).or_insert(0u32)+=1;
            }}
        }
        let s=raw.as_str();
        let parent=bit(1).then_some(f);
        let missing=bit(2);
        let name=if bit(4) {piece} else {"n"};
        let row=url_expected(name,s,parent,missing);
        check!("routing_url",s,adapter::url_json(name,s,parent,missing),row.to_string());
        let (fields,ends)=adapter::route_json_fields([name,s,piece]);
        let tags=bit(8) as u32 | (missing as u32)<<1 | (parent.is_some() as u32)<<2;
        let key=json!([[[name,s,parent,bit(8),missing]],[piece],bit(16),bit(32).then_some(1)]);
        check!("routing_record",s,adapter::key_json(&fields,&ends,&[f,tags],bit(16),bit(32)),key.to_string());
        check!("routing_list",s,adapter::manifest_json(&[row.to_string(),key.to_string()]),json!([row,key]).to_string().into_bytes());
        let width=(f as usize%31)+1;
        let assembled=k::list_chunks(&[row.to_string(),key.to_string()],width);
        check!("routing_fragment",s,assembled,Ok(json!([row,key]).to_string().into_bytes()));
        let chunked=k::link_chunks(s,bit(1),true,width).map(|(base,mode,fragment,path)|{
            (format!("{}{}{}",["","C","A"][mode],base,&s[fragment..]),path)
        });
        check!("routing_link_piece",s,chunked,href(bit(1),s).map(|h|(h,is_path_href(s))).map_err(|_|-3));
        let draft=format!("a\0{}\0b\01\0",if bit(2){1}else{2});
        check!("routing_next_slot",s,k::expand_slots(draft.as_bytes(),&[s,piece],width),Ok(format!("a{}b{s}",if bit(2){s}else{piece})));
        let files=format!("index.html{s}");
        let chosen=if bit(2){s}else if bit(4){"index.html"}else{"404.html"};
        let expected=["index.html",s].iter().position(|file|*file==chosen).map_or(0,|n|n as i64+1);
        check!("routing_duplicate",s,k::web_routing_duplicate(chosen.as_bytes(),files.as_bytes(),&[0,10,files.len() as u32]).unwrap(),expected);
        let pattern=format!("/:a/{s}/:b/:a");
        let table=exact_route::Table{routes:vec![
            exact_route::Route{name:"old".into(),pattern:"/:b/:p".into(),parent:None,tab:false,notfound:bit(16),allowed_values:None},
            exact_route::Route{name:"r".into(),pattern:pattern.clone(),parent:None,tab:false,notfound:missing,allowed_values:None}]};
        let pool=format!("old/:b/:pr{pattern}");
        let strs=[0,3,3,6,9,1,10,pattern.len() as u32];
        let initial=bit(32);
        let render=(f>>6)%3;
        let rows=[0,1,bit(16) as u32,1,2,3,missing as u32,render];
        let want=(!missing&&(initial||render==1||render==2)).then(||(1,own_params(&table,1)));
        check!("routing_resolve",s,adapter::resolve_rows(initial,"r",pool.as_bytes(),&strs,&rows,&[1,2]),want);
        let mut bytes=s.as_bytes();
        if i%9==0 {
            special.clear();special.extend(bytes);special.push((i/9) as u8);
            bytes=&special;
        }
        let valid=std::str::from_utf8(bytes);
        check!("routing_path",bytes,k::web_routing_path(bytes).unwrap(),valid.map(|p|is_path_href(p) as i64).unwrap_or(-2));
        let mut meta=[0;2];
        let n=k::web_routing_href(bytes,bit(1) as u8,&mut meta,&mut dst).unwrap();
        let result=if n<0 {Err(n)}else{
            Ok(format!("{}{}{}",["","C","A"][meta[0] as usize],std::str::from_utf8(&dst[..n as usize]).unwrap(),&valid.unwrap()[meta[1] as usize..]))
        };
        check!("routing_href",bytes,result,valid.map_err(|_|-2).and_then(|p|href(bit(1),p).map_err(|_|-3)));
        let n=k::web_routing_names(bytes,&[bytes.len() as u32],u32::MAX,&mut spans,&mut [0]).unwrap();
        let names=if n<0 {Err(n)} else {Ok(spans[..3*n as usize].chunks_exact(3).map(|r|&valid.unwrap()[r[0] as usize..][..r[1] as usize]).collect::<Vec<_>>())};
        check!("routing_names",bytes,names,valid.map(params).map_err(|_|-2));
        let n=k::web_routing_publication(9,0,bytes,&[],&[0],&mut meta,&mut dst).unwrap();
        let actual=if n<0{Err(n)}else{Ok(&dst[..n as usize])};
        let expected=valid.map_err(|_|-2).and_then(|p|if invalid(p){Err(-5)}else if p=="/"{Ok("/index.html".to_owned())}else{Ok(format!("{p}{}/index.html",p.trim_matches('/')))});
        check!("routing_publication",bytes,actual,expected.as_ref().map(|p|p.as_bytes()).map_err(|e|*e));
        let n=k::web_routing_manifest(0,0,s.as_bytes(),b"x",&[],&mut dst).unwrap();
        check!("routing_manifest",s,&dst[..n as usize],json!({"pattern":s,"document":"x"}).to_string().as_bytes());
        let fields=format!("{s},=value,foo=bar=,a,,a=");
        for mode in 0..4 {
            let input=if mode<2 && bit(1){fields.as_str()}else{s};
            let n=k::web_routing_fields(mode,input.as_bytes(),&mut spans).unwrap();
            let actual=spans[..3*usize::try_from(n).unwrap()].chunks_exact(3).map(|r|{
                let [a,b,d]=[r[0] as usize,r[1] as usize,r[2] as usize];
                if mode==1 {(&input[a..d],&input[d+1..b],false)}else{(&input[a..b],"",mode==2&&d!=0)}
            }).collect::<Vec<_>>();
            let expected=match mode {
                0 if !input.is_empty()=>input.split(',').map(|p|(p,"",false)).collect(),
                1=>input.split(',').filter_map(|p|p.split_once('=')).map(|(k,v)|(k,v,false)).collect(),
                2 if input!="/"=>input.trim_start_matches('/').split('/').map(|p|(p,"",!p.starts_with(':'))).collect(),
                _=>vec![],
            };
            check!("routing_fields",(mode,input),actual,expected);
        }
        let table=format!("x{s}");
        let end=table.len() as u32;
        let policy=f&3;
        let lookup=if bit(8){39}else{7};
        let text=&[0,1,end];
        let matched=policy!=3&&(lookup==39||policy!=0);
        check!("routing_entry",s,k::web_routing_entry(lookup,s.as_bytes(),table.as_bytes(),text,&[3,policy]).unwrap(),if matched{2}else{0});
        let index=if s=="x" {0}else{1};
        check!("routing_source",s,k::web_routing_source(s.as_bytes(),table.as_bytes(),text).unwrap(),index);
        let page=(f>>6)%3;
        let guarded=bit(32);
        let gate=f%3;
        let allowed=gate!=1 && index<i64::from(page) && (!guarded||index==1);
        check!("routing_resource",s,k::web_routing_resource(gate,s.as_bytes(),table.as_bytes(),text,&[page],&[1],guarded as u8).unwrap(),if allowed{1+index}else{0});
        let body=["","json","graphql",s][(f>>27&3) as usize];
        let kind=(f>>4)%7;
        check!("routing_supported",s,k::web_routing_supported(body.as_bytes(),s.as_bytes(),&[kind]).unwrap(),(matches!(body,""|"json"|"graphql")&&!s.contains('{')&&kind<5) as i64);
        let mut root=[0];
        let n=k::web_routing_table(s.as_bytes(),&[0,s.len() as u32],&[u32::MAX],&[f&7],bit(8) as u8,&mut root).unwrap();
        let capture=s.split('/').any(|p|p.starts_with(':'));
        let flags=capture as i64+2*(f&7) as i64+16*(capture&&!bit(1)) as i64+128*(capture||bit(1)||bit(8)) as i64;
        check!("routing_table",s,(n,root[0]),(flags,if bit(1){u32::MAX}else{0}));
        check!("routing_varies",bytes,k::web_routing_varies(f&7,bytes).unwrap(),valid.map(|v|(f&7!=0||v.contains("__exact_")) as i64).unwrap_or(-2));
        let suffix="})();</script>";
        let script=if bit(16){format!("{s}{suffix}")}else{s.to_owned()};
        let n=k::web_routing_splice(script.as_bytes(),b"!",bit(8) as u8,&mut dst).unwrap();
        let expected=match script.strip_suffix(suffix){Some(head)=>Ok(format!("{head}!{suffix}")),None if bit(8)=>Err(-3),None=>Ok(script.clone())};
        check!("routing_splice",&script,if n<0{Err(n)}else{Ok(&dst[..n as usize])},expected.as_ref().map(|v|v.as_bytes()).map_err(|e|*e));
        let helper=if bit(1){"function each("}else{"function patch("};
        let runtime=format!("prefix{helper}{s}node.onclick=row.press||null;r.exact=more");
        let n=k::web_routing_patch_runtime(runtime.as_bytes(),bit(1) as u8,&mut dst).unwrap();
        let inner=runtime.split_once(helper).unwrap().1.split_once("r.exact=").unwrap().0;
        check!("routing_patch_runtime",&runtime,&dst[..n as usize],format!("{helper}{inner}").replace("node.onclick=row.press||null;","").as_bytes());
        let t=requests::Transport{startup:bit(1),development:bit(2),keyed:bit(4),mutations:bit(8),app_mutations:bit(16),modules:bit(32)};
        check!("routing_decode",f,k::web_routing_decode(f&63).unwrap(),t.decode_from_row() as i64);
        check!("routing_attach",f,adapter::attach_launch(bit(1)),requests::attach_launch(bit(1)));
        let initial=bit(32);
        let flags=f&31;
        let top=(f>>6)&3;
        let request=if initial && flags&3!=3 || !initial && flags!=7 {0}
            else if top==0{1}else if top==3{2}else if initial{0}else if top==1{-4}else{-5};
        check!("routing_top",f,k::web_routing_top(flags,top,initial as u8).unwrap(),request);
        let early=bit(512)||bit(16);
        let actions=(bit(8)&&!bit(256)) as i64 + 2*(early&&bit(2)) as i64 + 4*(early&&!bit(256)) as i64;
        check!("routing_controls",f,k::web_routing_controls(f&1023).unwrap(),actions);
        check!("routing_initial",f,k::web_routing_initial(f&7,&[gate]).unwrap(),(f&7==7&&gate!=1) as i64);
        let rows=[0,f&3,f&7,1];
        check!("routing_early",f,k::web_routing_early(&rows).unwrap(),bit(1) as i64);
        check!("routing_fresh",f,k::web_routing_fresh(&rows,1).unwrap(),(f&3!=1) as i64);
        let mut ids=[0;2];
        let n=k::web_routing_guards(f&3,&[0,1,0],&[1,1,2],&[7,5],&mut ids).unwrap();
        check!("routing_guards",f,(n,ids),match f&3 {0=>(3,[7,5]),1=>(0,[0,0]),_=>(1,[0,0])});
        let session=format!("{s}/*embed{{*/outer/*}}else{{*/nested/*}}embed*//*back{{*/b/*}}else{{*/n/*}}back*/");
        let flags=(1<<26)|(1<<24)|(f&1)|((f&2)<<14);
        let n=k::web_routing_session(session.as_bytes(),flags,0,&mut dst).unwrap();
        let expected=select_template(&select_template(&session,"embed",bit(1)),"back",bit(2));
        check!("routing_session",&session,&dst[..n as usize],expected.as_bytes());
        let mut kept=format!("{piece}{s}/*redo{{*/r/*}}else{{*/q/*}}redo*//*arrival.cover*//*arrival.pane*//*arrival.overlay*//*route.blur*/");
        if bit(8){kept=kept.replace("/*arrival.cover*/",if bit(16){""}else{"/*arrival.cover*//*arrival.cover*/"});}
        let n=k::web_routes_emit(kept.as_bytes(),f&1023,f>>1,&[],s.as_bytes(),&mut dst).unwrap();
        let expected=finish(kept.clone(),f&1023,f>>1,s);
        check!("routes_emit",&kept,if n<0{Err(n)}else{Ok(&dst[..n as usize])},expected.as_ref().map(|v|v.as_bytes()).map_err(|_|-3));
        let n=k::web_routing_pane(bit(4) as u8,s.as_bytes(),&mut dst).unwrap();
        let pane=if bit(4){format!("'data-route-pane':({s}?'':null)")}else{"'data-route-pane':''".into()};
        check!("routing_pane",s,&dst[..n as usize],pane.as_bytes());
        let name=["","a","ab","💡"][(f>>30) as usize];
        let nested=if bit(1) {"/*child{*/x/*}else{*/y/*}child*/"}else{""};
        let text=format!("{s}/*{name}{{*/{nested}{piece}/*}}else{{*/{s}/*}}{name}*/");
        let n=k::web_routing_select(text.as_bytes(),name.as_bytes(),bit(2) as u8,&mut dst).unwrap();
        check!("routing_select",(&text,name),&dst[..n as usize],select_template(&text,name,bit(2)).as_bytes());
        let key=if bit(4) {"/*}else{*/"}else{name};
        let n=k::web_routing_hook(text.as_bytes(),key.as_bytes(),s.as_bytes(),&mut dst).unwrap();
        check!("routing_hook",(&text,key),if n<0{Err(n)}else{Ok(&dst[..n as usize])},active::events::replace_once(&text,key,s).as_ref().map(|v|v.as_bytes()).map_err(|_|-3));
        let (cut,original)=if bit(128){
            (k::cut_chunks(&text,name,bit(2),None,width),Ok(select_template(&text,name,bit(2))))
        }else{
            (k::cut_chunks(&text,key,false,Some(s),width),active::events::replace_once(&text,key,s).map_err(|_|-3))
        };
        check!("routing_cut",(&text,key,width),cut,original);
        let cond=Term::Eq(Box::new(Term::RouteName),Box::new(Term::Literal(Value::str(s))));
        let inner=if bit(2){Term::Param((f>>16) as u16)}else{Term::Query(s.into())};
        let t=if bit(4096) {
            let record=|n|Box::new(Term::Literal(Value::record(vec![Value::list(vec![Value::some(Value::Number(n)),Value::Unit]),Value::NONE])));
            Term::Eq(record(-0.0),record(if bit(8192){0.0}else{f64::NAN}))
        }else{Term::If(Box::new(if bit(1){Term::Not(Box::new(cond))}else{cond}),Box::new(inner),Box::new(Term::Literal(Value::Bool(bit(4)))))};
        let own=if bit(16){Some(&[0,1][..])}else{None};
        let ty=[TypeKind::String,TypeKind::Number,TypeKind::Bool][(f%3) as usize];
        check!("routing_js",&t,adapter::js_for_kind(&t,ty),js_for_kind(&t,ty));
        check!("routing_decide",&t,folded(adapter::decide(&t,own,"a")),folded(decide(&t,own,"a")));
        let mut boot=format!("{piece}{s}\n{}{}{}", "/*work{*/a/*}else{*/b/*}work*/".repeat(8),"/*args{*/c/*}else{*/d/*}args*/".repeat(2),piece);
        let mut sender=format!("{s}/*request.options*//*request.dispatch*//*request.finish*/{} {piece}/*keep-headers{{*/keep/*}}keep-headers*/{piece}","/*reply{*/a/*}else{*/b/*}reply*/".repeat(4));
        if i%4096==0 {
            let reversed=sender.replace("/*keep-headers{*/","@KH@").replace("/*}keep-headers*/","/*keep-headers{*/").replace("@KH@","/*}keep-headers*/");
            let old=std::panic::take_hook();
            std::panic::set_hook(Box::new(|_|{}));
            let expected=std::panic::catch_unwind(||requests::transport_with_headers(&reversed,bit(1),bit(2),bit(4),bit(8)));
            let actual=std::panic::catch_unwind(||adapter::transport_with_headers(&reversed,bit(1),bit(2),bit(4),bit(8)));
            std::panic::set_hook(old);
            assert!(expected.is_err());
            check!("routing_sender_checked",&reversed,actual.is_err(),expected.is_err());
            check!("routing_sender_checked",&reversed,k::web_routing_sender_checked(reversed.as_bytes(),f&15,&mut dst).unwrap(),-11);
        }
        let mut wire=format!("{s}{WIRE}");
        if bit(32) {
            let break_marker=|body:&mut String,markers:&[&str]|{
                let key=markers[((f>>8) as usize)%markers.len()];
                *body=body.replacen(key,&key.repeat(if bit(64){2}else{0}),1);
            };
            break_marker(&mut boot,&["/*work{*/","/*}work*/","/*args{*/","/*}args*/","/*}else{*/"]);
            break_marker(&mut sender,&["/*reply{*/","/*}else{*/","/*}reply*/","/*keep-headers{*/","/*}keep-headers*/","/*request.finish*/","/*request.dispatch*/","/*request.options*/"]);
            break_marker(&mut wire,&["/*request.factory*/","/*request.encode*/","/*request.transport*/","/*request.startup*/","/*request.grant*/","/*request.send*/","/*request.decode*/","/*request.retire*/"]);
        }
        check!("routing_boot_checked",&boot,adapter::launch_template(&boot,bit(1),bit(2)),requests::launch_template(&boot,bit(1),bit(2)));
        check!("routing_sender_checked",&sender,adapter::transport_with_headers(&sender,bit(1),bit(2),bit(4),bit(8)),requests::transport_with_headers(&sender,bit(1),bit(2),bit(4),bit(8)));
        let t=requests::Transport{startup:bit(1),development:bit(2),keyed:bit(4),mutations:bit(8),app_mutations:bit(16),modules:bit(2048)};
        check!("route_requests_emit",&wire,adapter::wire_transport(&wire,bit(128),t,bit(256),bit(512)),requests::wire_transport(&wire,bit(128),t,bit(256),bit(512)));
    }
    println!("{}",serde_json::to_string(&counts).unwrap());
}
