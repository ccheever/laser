
// Exercise the entire map, including unrelated assets, missing names and
// overwritten modules, against the original maybe_wrap_documents body.
pub fn compare_publication(){
    use crate::published::{flat,unflat,Files};
    let mut plan=Plan{resources:vec![],router:None,encoded:vec![]};
    let (mut draft,mut tmp,mut dst)=(vec![0;1<<20],vec![0;1<<20],vec![0;1<<20]);
    let mut seed=0xe102a91du32;
    let (mut changed,mut inserted,mut replaced,mut skipped)=(0,0,0,0);
    for i in 0..1_000_000usize{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut files=Files::from([("a.png".into(),seed.to_le_bytes().to_vec()),
            ("b".into(),vec![255]),("Ω".into(),vec![])]);
        let mut names=BTreeSet::from(["missing".to_string(),"b".to_string()]);
        plan.router=(i%3==0).then_some(());
        plan.resources.resize((i%11==0) as usize,());
        plan.encoded=if i%7==0{seed.to_le_bytes().to_vec()}else{vec![]};
        if i<512{
            let count=[1,3,4,5][i%4];
            let len=[23999,24000,47999,48000,48001,24001,51000][i/4%7];
            for j in 0..count{
                let mut body=format!("const r=document.currentScript.parentElement;document.currentScript.remove();coldPatch=true;/*{seed}*/");
                if i%5==0{body.push_str("if(!startupBoundary(activate))activate();")}
                if i%3==1{body.push_str(&format!("let nav=routeShape({{id:{j},url:routeAddress()}});if(start.router){{}}"));}
                body.push_str(&" ".repeat(len-body.len()));
                let html=format!("<head></head><p data-exact-route-requests>{j}</p><script>(()=>{{{body}}})();</script>");
                let name=format!("é/{j}.html");
                names.insert(name.clone());
                files.insert(name,html.into_bytes());
            }
            if i%2==0{
                let mut preview=files.clone();
                maybe_wrap_documents(&plan,&crate::Build,&Census,&names,&mut preview);
                for name in preview.keys().filter(|s|s.ends_with(".js")){
                    files.insert(name.clone(),vec![0,255]);
                }
            }
        }else{
            let key=format!("{seed}.html");
            if seed%3!=0{names.insert(key.clone());}
            if seed%4!=0{files.insert(key,format!("<p>{seed}</p>").into_bytes());}
            if i%13==0{names.clear();}
            if i%17==0{files.clear();}
        }
        let mut expected=files.clone();
        maybe_wrap_documents(&plan,&crate::Build,&Census,&names,&mut expected);
        if files==expected{skipped+=1;}else{changed+=1;}
        for (k,v) in &expected{
            if k.ends_with(".js"){
                if files.contains_key(k){if files[k]!=*v{replaced+=1;}}else{inserted+=1;}
            }
        }
        let input=flat(&files);
        let mut keys=Vec::new();
        let mut ends=Vec::new();
        for name in &names{
            keys.extend_from_slice(name.as_bytes());
            ends.push(keys.len() as u32);
        }
        let (mut ids,mut stops,mut info,mut leaders,mut rows)=([0;8],[0;8],[0;24],[0;8],[0;32]);
        let n=k::web_transaction_files_lazy(&input,&keys,&ends,!plan.resources.is_empty(),plan.router.is_some(),
            &plan.encoded,&mut ids,&mut stops,&mut info,&mut leaders,&mut rows,&mut draft,&mut tmp,&mut dst).unwrap();
        assert!(n>=0,"publication {i}: {n}");
        let result=&dst[..n as usize];
        assert!(result==flat(&expected),"ordered files differ for {i}");
        assert!(unflat(result)==expected);
    }
    assert!(changed>0 && inserted>0 && replaced>0 && skipped>0);
    println!("{}",serde_json::json!({"maps":changed+skipped,"changed":changed,"inserted":inserted,
        "replaced":replaced,"unchanged":skipped}));
}
