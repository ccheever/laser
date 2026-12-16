// Compare complete output and the first failure. The reference functions
// come from the pinned sources, with the same provider views as writers.rs.
fn compare_writers() {
    let rows:Vec<Vec<_>>=include_str!(env!("PATCH")).lines().map(|line|line.split('\t').collect()).collect();
    let mut seed=0x31b94237u32;
    let (mut dst,mut tmp,mut key,mut error)=(vec![0;65536],vec![0;65536],vec![0;65536],vec![0;65536]);
    let (mut accepted,mut deferred,mut checked)=(0,0,0);
    let (mut reversed,mut windows,mut prefixes)=(0,0,0);
    let tokens=["<",">","'","\""," data-k=\"n","0","1","9","a","é","\t","\0","\n",
                EARLY_RECORDER_HEAD,EARLY_RECORDER_TAIL," data-k=\"n1\""];
    let mut grammar=0x81f3dc75u32;
    let raw=format!("const regionViews=new Map();const r=document.currentScript.parentElement;document.currentScript.remove();coldPatch=true;{LOAD_REGION_ORIG}function regionRunLink(){{}}function regionEntryChange(){{}}routeURL(routeAddress(),true),routeAddress(),x===routeAddress()");
    let needles=["const r=document.currentScript.parentElement;",LOAD_REGION_ORIG,"function regionRunLink(","function regionEntryChange(","coldPatch=true","const regionViews=new Map("];
    let verify=verified_script();
    let mut plan=Plan::default();
    let (mut path,mut sri,mut sizes)=([0;54],[0;51],[0]);
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let f=&rows[(seed>>11) as usize%rows.len()];
        let head=(f[1]=="1")^(seed&64!=0);
        let routed=(f[2]=="1")^(seed&128!=0);
        let mut dom=format!("/*é{seed}*/{}/*{i}*/",f[0]);
        if seed&7==0 {
            let pos=(seed>>8) as usize%dom.len();
            if dom.is_char_boundary(pos){dom.insert(pos,'!')}
        }
        let want=wire_cold_patch(dom.clone(),head,routed,f[3],f[4],f[5],f[6]);
        let count=k::web_transaction_wire_cold_patch(dom.as_bytes(),head,routed,f[3].as_bytes(),f[4].as_bytes(),
            f[5].as_bytes(),f[6].as_bytes(),&mut dst,&mut key,&mut tmp).unwrap();
        match want {
            Ok(s)=>{assert_eq!(count,s.len() as i64,"patch {i}");assert_eq!(s.as_bytes(),&dst[..s.len()],"patch {i}");accepted+=1;}
            Err(msg)=>{
                assert!(count < -1,"patch {i}: {count}");
                let n=k::web_transaction_patch_error(count,&key,f[3].as_bytes(),f[4].as_bytes(),&mut tmp,&mut error).unwrap();
                assert_eq!(n,msg.len() as i64,"error {i}");
                assert_eq!(msg.as_bytes(),&error[..msg.len()],"error {i}");
            }
        }
        let variant=if i==0 {27} else {(seed>>16)%32};
        let doc=TxDoc{url:String::new(),file:String::new(),route_name:String::new(),
            has_inline_tabs:variant==1,has_reactive_each:variant==2,has_cold_handlers:variant==3||variant==4};
        plan.timers.resize((variant==5) as usize,());
        plan.resources.resize((variant==6) as usize,());
        plan.module_events.resize((variant==7) as usize,());
        plan.tools.resize((variant==8) as usize,());
        plan.sequences.resize((variant==9) as usize,());
        plan.facts.drawings.0=variant==10;
        plan.facts.media.0=variant==11;
        plan.facts.modules.0=variant==12;
        plan.window=variant==28;
        if plan.window{windows+=1;}
        let mut body=raw.clone();
        match variant {
            4 if seed%64==0=>body.push_str(&" ".repeat(15999+(i%3)-raw.len())),
            13..=18=>body=body.replace(needles[(variant-13) as usize],"!"),
            19=>body.push_str("data-exact-height-target"),
            20=>body.push_str("r._focus"),
            21=>body.push_str("data-exact-viewport"),
            22=>body.push_str("document.currentScript"),
            23=>body.push_str("})();</script>"),
            24=>body.push_str("routeURL(routeAddress(),true)"),
            25|26=>body.push_str(&verify.repeat((variant-24) as usize)),
            _=>()
        }
        let mut prefix=match seed%8 {
            0=>format!("{EARLY_RECORDER_TAIL}{EARLY_RECORDER_HEAD}"),
            1=>format!("{EARLY_RECORDER_TAIL}!{EARLY_RECORDER_HEAD}"),
            2=>format!("{EARLY_RECORDER_TAIL}{EARLY_RECORDER_HEAD}x{EARLY_RECORDER_TAIL}"),
            3=>format!("{EARLY_RECORDER_HEAD}{EARLY_RECORDER_TAIL}"),
            _=>String::new(),
        };
        if seed%8<=2 {reversed+=1;}
        for _ in 0..((seed>>20)%23){
            grammar=grammar.wrapping_mul(1664525).wrapping_add(1013904223);
            prefix.push_str(tokens[(grammar>>28) as usize]);
        }
        prefix.push_str(&format!("<head></head><p data-k=\"n{seed}\">é"));
        let expected=strip_cold_data_k(&strip_early_recorder(&prefix));
        let n=k::web_transaction_wake_prefix(prefix.as_bytes(),&mut dst)
            .unwrap_or_else(|err|panic!("prefix {i} {prefix:?}: {err:?}"));
        assert_eq!(n,expected.len() as i64,"prefix {i} {prefix:?}");
        assert_eq!(&dst[..expected.len()],expected.as_bytes(),"prefix {i} {prefix:?}");
        prefixes+=1;
        let html=format!("{prefix}<script>(()=>{{{body}}})();</script>tail{i}");
        let mut files=BTreeMap::new();
        let mut integrity=BTreeMap::new();
        if seed&1!=0 {integrity.insert(format!("/x{seed}"),"sha256-è".into());}
        if seed&2!=0 {integrity.insert("/b".into(),"sha256-\"a".into());}
        if variant==27 {
            integrity.insert(String::new(),"\0\t\r\n\x7f\u{2028}雪".into());
            integrity.insert("\\\"".into(),String::new());
        }
        if i==0 {
            for j in 0..2000 {integrity.insert(format!("/m{j}"),format!("v{j}"));}
        }
        let mut store=Vec::new();
        let mut pairs=Vec::new();
        for (name,value) in &integrity {
            for s in [name,value]{pairs.extend([store.len() as u32,s.len() as u32]);store.extend(s.as_bytes());}
        }
        assert_eq!(adapter_limits::pairs_tx(&integrity).unwrap(),(store.clone(),pairs.clone()));
        let want=maybe_defer_boot(&plan,variant!=0,&doc,&html,&integrity,&mut files).unwrap();
        let count=k::web_transaction_maybe_defer_boot(html.as_bytes(),variant!=0,doc.has_inline_tabs,
            doc.has_reactive_each,doc.has_cold_handlers,!plan.timers.is_empty(),!plan.resources.is_empty(),
            !plan.module_events.is_empty(),!plan.tools.is_empty(),!plan.sequences.is_empty(),
            plan.facts.drawings.0,plan.facts.media.0,plan.facts.modules.0,plan.window,
            &store,&pairs,&mut dst,&mut tmp,&mut path,&mut sri,&mut sizes).unwrap();
        if i==0 {assert!(want.is_some());}
        if plan.window {assert!(want.is_none());}
        if let Some(w)=want{
            deferred+=1;
            assert_eq!(count,w.html.len() as i64,"wake {i}");
            assert_eq!(w.html.as_bytes(),&dst[..w.html.len()],"wake {i}");
            assert_eq!(w.boot_path.as_bytes(),&path);
            assert_eq!(files[&w.boot_path].as_slice(),&tmp[..sizes[0] as usize]);
            let mut url=[0;55];
            assert_eq!(k::web_transaction_boot_url(&path,&mut url).unwrap(),55);
            assert_eq!(w.integrity[std::str::from_utf8(&url).unwrap()].as_bytes(),&sri);
        }else{assert_eq!(count,0,"wake {i}");assert!(files.is_empty());}
        checked+=1;
    }
    assert!(accepted>0 && deferred>0 && reversed>0 && windows>0);
    println!("{}",serde_json::json!({"patch":checked,"written":accepted,"wake":checked,"deferred":deferred,"prefixes":prefixes,"tail_before_head":reversed,"window":windows}));
}
