use crate::k;
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet,HashMap};
pub struct Plan{resources:Vec<()>,router:Option<()>,pub encoded:Vec<u8>}
pub struct Census;
fn eligible_plan(_: &Plan,_:&crate::Build,_:&Census)->bool{true}

pub fn compare(){
    let (mut tmp,mut dst)=(vec![0;1<<20],vec![0;1<<20]);
    let mut path=[0;54];
    let mut sizes=[0;2];
    let mut plan=Plan{resources:vec![],router:None,encoded:vec![]};
    let mut seed=429317u32;
    let (mut accepted,mut published,mut shared)=(0,0,0);
    let (mut singles,mut batches,mut large)=(0,0,0);
    for i in 0..1_000_000{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut html=format!("<p>é{seed}</p>");
        if i>=512 {
            let tags=["<script>(()=>{","coldPatch=true;","})();</script>","\u{0}","\u{001b}","let nav=",
                      "routeShape({", "})",";if(start.router","<head>","</head>","\r\n","}", "","é","🍂"];
            for j in 0..(seed%9){html.push_str(tags[((seed>>(j*3))&15) as usize]);}
            let r=wrap_document(&plan,&html);
            assert!(r.is_none());
            assert_eq!(k::web_transaction_single(html.as_bytes(),false,false,&mut dst,&mut tmp,&mut path,&mut sizes).unwrap(),0,"single {i}: {html:?}");
            singles+=1;
            let mut input=html.into_bytes();
            input.push((i&255) as u8);
            let mut files=BTreeMap::from([("x".to_string(),input.clone())]);
            let names=BTreeSet::from(["x".to_string()]);
            maybe_wrap_documents(&plan,&crate::Build,&Census,&names,&mut files);
            let n=k::web_transaction_lazy_batch(&input,&[input.len() as u32],!plan.resources.is_empty(),plan.router.is_some(),
                &plan.encoded,&mut [0;3],&mut [0],&mut [0;4],&mut dst,&mut tmp).unwrap();
            assert_eq!(files["x"],input,"short batch {i}");
            assert_eq!(n,0,"batch {i} {input:?}");
            batches+=1;
            continue;
        }
        large+=1;
        let count=[1,3,4,5][i%4];
        let length=[23999,24000,47999,48000,48001,24001,51000][(i/4)%7];
        let startup=i%5==0;
        plan.router=(i%3==0).then_some(());
        plan.resources.resize((i%11==0) as usize,());
        plan.encoded=if i%7==0{seed.to_le_bytes().to_vec()}else{vec![]};
        let mut source=BTreeMap::new();
        let mut requested=BTreeSet::new();
        let mut docs=Vec::new();
        let mut ends=Vec::new();
        requested.insert("missing".to_owned());
        source.insert("asset".to_owned(),vec![255]);
        for j in 0..count{
            let mut raw=format!("const r=document.currentScript.parentElement;document.currentScript.remove();coldPatch=true;/*{seed}*/");
            if startup{raw.push_str("if(!startupBoundary(activate))activate();")}
            match i%9 {
                0=>raw.push_str("function routeInput("),
                1=>raw.push_str("function regionRunLink(){}function regionEntryChange(){}"),
                2=>raw.push_str("function routeInput(){}navigation.addEventListener('navigate',event=>{});navigation.addEventListener('currententrychange',({navigationType})=>{});"),
                3=>raw.push_str("r._focus"),
                4=>raw.push_str("document.currentScript"),
                _=>()
            }
            let expr=format!("{{id:{j},url:routeAddress()}}");
            match i%3{
                0=>raw.push_str(&format!("let nav=routeShape({expr});if(start.router){{}}")),
                1=>raw.push_str(&format!("let nav={expr};if(start.router){{}}")),
                _=>()
            }
            raw.push_str(&" ".repeat(length-raw.len()));
            let guard=match i%13{0=>"data-exact-height-target",1=>"data-exact-viewport",_=>"data-exact-route-requests"};
            html=format!("<head></head><p {guard}>{j}</p><script>(()=>{{{raw}}})();</script>");
            let name=format!("{j}.html");
            requested.insert(name.clone());
            source.insert(name,html.as_bytes().to_vec());
            docs.extend(html.as_bytes());
            ends.push(docs.len() as u32);
        }
        let resource=!plan.resources.is_empty();
        let router=plan.router.is_some();
        let r=wrap_document(&plan,&html);
        let result=k::web_transaction_single(html.as_bytes(),resource,router,&mut dst,&mut tmp,&mut path,&mut sizes).unwrap();
        if let Some((body,asset))=r{
            accepted+=1;
            assert_eq!(result,1,"single {i}");
            assert!(body.as_bytes()==&dst[..sizes[0] as usize],"single html {i}");
            if let Some((name,bytes))=asset{
                assert_eq!(name.as_bytes(),&path);
                assert!(bytes==tmp[..sizes[1] as usize],"single JS {i}");
            }else{assert_eq!(sizes[1],0);}
        }else{assert_eq!(result,0,"single {i}");}
        singles+=1;
        let mut expected=source.clone();
        maybe_wrap_documents(&plan,&crate::Build,&Census,&requested,&mut expected);
        let (mut info,mut leaders,mut rows)=(vec![0;count*3],vec![0;count],vec![0;count*4]);
        let n=k::web_transaction_lazy_batch(&docs,&ends,resource,router,&plan.encoded,&mut info,&mut leaders,&mut rows,&mut dst,&mut tmp).unwrap();
        assert!(n>=0,"batch {i}: {n}");
        published+=n;
        let mut assets=0;
        for r in rows.chunks_exact(4).take(n as usize){
            let a=r[1] as usize;
            let b=a+r[2] as usize;
            source.insert(format!("{}.html",r[0]),dst[a..b].to_vec());
            if r[3]>0{
                assets+=1;
                source.insert(std::str::from_utf8(&dst[b..b+54]).unwrap().to_string(),dst[b+54..b+54+r[3] as usize].to_vec());
            }
        }
        assert!(source==expected,"batch bytes {i} count={count} len={length} n={n}");
        batches+=1;
        if n>=4 && !startup && assets==1{shared+=1;}
    }
    assert!(accepted>0 && shared>0);
    println!("{}",serde_json::json!({"single":singles,"large":large,"wrapped":accepted,"batches":batches,"published":published,"shared":shared}));
}
