// Included in the private routes module of a scratch test build.
#[cfg(test)]
mod history_probe {
    use super::*;
    use crate::history_input::Input;
    use exact_plan::{Opcode as O, Stdlib};
    use exact_plan::bytecode::{Instruction,instructions};
    use std::io::Write;
    impl Input {
        pub(crate) fn record(&self,name:&str,answer:&[u8]) {
            fn hex(x:&[u8])->String { x.iter().map(|b|format!("{b:02x}")).collect() }
            let mut file=std::fs::OpenOptions::new().append(true).create(true).open(std::env::var_os("HISTORY_TRACE").unwrap()).unwrap();
            writeln!(file,"{name}\t{}\t{}\t{}",self.m.iter().map(u32::to_string).collect::<Vec<_>>().join(","),hex(&self.data),hex(answer)).unwrap();
        }
    }
    fn movement(plan:&Plan, code:&[Instruction], router:u64) {
        for allow in [true,false] {
            let mut input=Input::new(&[router as u32,(router>>32) as u32,allow as u32]);
            input.code(plan,code);
            let answer=moves::stores_live(plan,code,router,allow);
            input.record("stores_live",&[answer.is_some() as u8]);
        }
    }
    fn text(raw:&mut exact_plan::Plan,s:&str)->exact_plan::StrId {
        raw.strings.push(s);
        exact_plan::StrId(raw.strings.len() as u32-1)
    }
    // Window runtimes over the routing conformance app (route guards, two
    // identity queries) and the multi-window app, with policy and parameter
    // rows reordered, repeated and past the routes, and route names that
    // need inline-script escaping.
    fn window_cases() {
        use crate::route_window as w;
        use exact_plan::RoutesId;
        let conf=include_str!("../tests/route_conformance.rs");
        let rich=conf.split_once("let rich_src = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
        let multi=include_str!("../tests/multi_window_1212.rs");
        let with_window=multi.split_once("let with_window = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
        let origins=[Option::None,Option::Some(""),Option::Some("/"),Option::Some("///"),Option::Some("https://app.exact.test"),
                     Option::Some("https://app.exact.test//"),Option::Some("a/b/")];
        for src in [rich,with_window] {
            let base=contract::compile(src).unwrap();
            for variant in 0..7 {
                let mut raw=base.clone();
                let routes=raw.routes.len() as u32;
                match variant {
                    0=>{}
                    1=>raw.route_guards.clear(),
                    2=>for (i,name) in ["</script>","<!--a","zz","a\u{2028}"].iter().enumerate() {
                        if let Option::Some(r)=raw.routes.get(i) {let id=r.name.0 as usize;raw.strings.set(id,*name);}
                    },
                    3=>{
                        raw.route_windows.reverse();
                        let first=raw.route_windows[0].clone();
                        let mut again=first.clone();again.policy=first.policy+5;raw.route_windows.push(again);
                        let mut far=first.clone();far.route=RoutesId(routes);raw.route_windows.push(far);
                        let mut root=first;root.route=RoutesId(0);root.policy=3;raw.route_windows.insert(0,root);
                    }
                    4=>{
                        let template=raw.route_params[0].clone();
                        for (route,name,query,identity,default) in [(routes-1,"b",true,true,"1"),(0,"z",true,true,""),
                            (routes-1,"a",true,true,"x</script>"),(routes,"far",true,true,""),(0,"q",true,false,""),(0,"p",false,true,"")] {
                            let mut row=template.clone();
                            row.route=RoutesId(route);row.is_query=query;row.identity=identity;
                            row.name=text(&mut raw,name);row.default_value=text(&mut raw,default);
                            raw.route_params.push(row);
                        }
                    }
                    5=>raw.route_params.reverse(),
                    _=>raw.router=Option::None,
                }
                let plan=Plan::new(&raw);
                for (i,origin) in origins.iter().enumerate() {
                    let id=[Option::None,Option::Some("com.exact.conformance")][i%2];
                    Input::window(&plan,id,*origin).record("window_emit",w::runtime(&plan,id,*origin).as_bytes());
                }
            }
        }
        // Split widths are keyed by route name too.
        let split=multi.split_once("let split_app = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
        let mut raw=contract::compile(split).unwrap();
        for (i,name) in ["</script>","<!--b"].iter().enumerate() {
            let id=raw.routes[i].name.0 as usize;
            raw.strings.set(id,*name);
        }
        sample(&Plan::new(&raw));
        // An authored inert binding, a zero minimum width and container
        // units, each of which selects a different part of the split CSS
        // and runtime. Source refuses minWidth=0, so the row is edited.
        let src=split.replace("    button press=goNote\n","    button press=goNote inert=false\n");
        assert!(src!=split);
        sample(&Plan::new(&contract::compile(&src).unwrap()));
        let mut raw=contract::compile(split).unwrap();
        raw.route_splits[0].min_width=0;
        sample(&Plan::new(&raw));
        raw.route_splits[0].min_width=600;
        let plan=Plan::new(&raw);
        plan.facts.container_units.set(true);
        for embed in [true,false] {
            Input::style(&plan,embed).record("split_style",split::style_for(&plan,embed).as_bytes());
        }
    }
    #[test]
    fn history_vectors() {
        route_instances::sample_instances();
        crate::web_persist::Settings::sample_shape();
        for authored in [true,false] {
            // Long roots cross the 32-byte parts of the streamed writer with
            // scalars, comment dashes and closing tags at every offset.
            let long=[format!("{}<!--{}-->{}</ScRiPt>",&"a".repeat(29),"λ🔥".repeat(5),"-".repeat(40)),"é".repeat(41),format!("{}\u{2028}</script>{}","🔥".repeat(9),"<!-".repeat(15))];
            for root in [Option::None,Option::Some(""),Option::Some("root"),Option::Some("</script>\u{2028}-->\"Λ")].into_iter().chain(long.iter().map(|s|Option::Some(s.as_str()))) {
                let mut html=Vec::new();
                crate::tab_keys::emit(&mut html,root,authored);
                let mut input=Input::new(&[authored as u32,root.is_some() as u32]);
                input.data.extend(root.unwrap_or_default().as_bytes());
                input.record("tab_emit",&html);
            }
            Input::new(&[authored as u32]).record("tab_install",crate::tab_keys::idempotent_inline_install(authored).as_bytes());
        }
        for s in ["x;function routeHref(r){return r}","","function routeHref(function routeHref("] {
            let href=Input{m:vec![],data:s.as_bytes().to_vec()};
            let value=fragments::fragment_href(s);
            let mut bytes=vec![value.is_err() as u8];
            bytes.extend(value.unwrap_or_else(|s|s).bytes());
            href.record("fragment_href",&bytes);
        }
        let test=include_str!("../tests/multi_window_1212.rs");
        let window=test.split_once("let with_window = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
        let links=test.split_once("let link_window_app = r#\"").unwrap().1.split_once("\"#;").unwrap().0;
        for src in [links,window] {
            let mut raw=contract::compile(src).unwrap();
            let router=raw.router;
            let target=raw.strings.iter().position(|s|s=="_exact_reuse");
            if src==links {assert!(target.is_some());}
            for value in ["_exact_auto","_exact_new","_exact_reuse","_exact_ne","_exact_newx","_blank",""]{
                if let Option::Some(index)=target {raw.strings.set(index,value);}
                for enabled in [false,true]{
                    raw.router=if enabled{router}else{Option::None};
                    let plan=Plan::new(&raw);
                    let mut args=Input::new(&[plan.router.is_some() as u32,crate::commands::selected(&plan).open_window as u32]);
                    args.targets(&plan);
                    use crate::route_window as w;
                    args.record("window_enabled",&[w::has_link_window(&plan) as u8,w::enabled(&plan) as u8]);
                }
            }
        }
        let plan=contract::compile(window).unwrap();
        sample(&Plan::new(&plan));
        for value in [r#""/ok""#,r#""/a#title""#,"label","encodeURIComponent(label)",r#"label == "x" ? "allowed" : "no""#,r##"label == "x" ? "#allowed" : "no""##] {
            let source=format!("component App:\n  state label = \"plain\"\n  action show:\n    label = \"#now\"\n  view:\n    column:\n      text ({value})\n      button(\"Show\", press=show)\n");
            let raw=contract::compile(&source).unwrap();
            let plan=Plan::new(&raw);
            for row in plan.bindings.iter() {
                Input::fragments(&plan,row.expr).record("fragment_link",&[fragments::fragment_link(&plan,row.expr) as u8]);
            }
        }
        let tabs=include_str!("../tests/routes/tab_stops.rs");
        for name in ["ROUTED","LIVE","LATE","FIXED_ROLES"] {
            let raw=tabs.split_once(&format!("const {name}: &str = r#\"")).unwrap().1.split_once("\"#;").unwrap().0;
            sample_tabs(&Plan::new(&contract::compile(raw).unwrap()));
        }
        let authored=tabs.split_once("fn authored(").unwrap().1;
        let mut parts=authored.split("r#\"").skip(1);
        let mut src=parts.next().unwrap().split_once("\"#").unwrap().0.to_owned();
        sample_tabs(&Plan::new(&contract::compile(&src).unwrap()));
        src.push_str(parts.next().unwrap().split_once("\"#").unwrap().0);
        sample_tabs(&Plan::new(&contract::compile(&src).unwrap()));
        // Ancestor walks: through a list whose role is conditional up to the
        // root, stopping at an inner list that is always a list, from a keyed
        // non-tab, from a keyed list, and from a list inside the last arm.
        let walks=r#"component App
  state wide = false
  state lastKey = ""
  action keySeen(k: string)
    lastKey = k
  view
    main
      row role=(wide ? "tablist" : "list")
        column
          button role="tab" keydown=keySeen
            text "A"
      row role="tablist"
        row role="tablist"
          button role="tab" keydown=keySeen
            text "B"
        button role="tab"
          text "C"
      row role="tablist"
        button role="button" keydown=keySeen
          text "D"
      column role="tablist" keydown=keySeen
        button role="tab"
          text "E"
      if wide
        row role="tablist"
          button role="tab" keydown=keySeen
            text "F"
"#;
        sample_tabs(&Plan::new(&contract::compile(walks).unwrap()));
        for (from,to) in [("role=(wide ? \"tablist\" : \"list\")","role=\"tablist\""),("role=\"button\" keydown","role=\"tab\" keydown")] {
            sample_tabs(&Plan::new(&contract::compile(&walks.replace(from,to)).unwrap()));
        }
        for header in ["", "  header \"X-Test\" \"yes\"","  header \"Authorization\" \"x\"","  header \"Cookie\" \"y\""] {
            let src=format!(r#"type Note = {{ title: string }}
source allNotes() -> Note[]:
  url "https://notes.example/notes"
{header}
component App:
  resource list = allNotes() as shape Note[] else empty() keep
  view:
    text "Hello"
"#);
            if header.contains("Cookie") {assert!(contract::compile(&src).unwrap_err().to_string().contains("Cookie"));continue;}
            let raw=contract::compile(&src).unwrap();
            let plan=Plan::new(&raw);
            let census=crate::census::Census::default();
            let mut mask=vec![0;plan.resources.len()];
            for i in crate::web_keep::eligible_indices(&plan,&census) {mask[i]=1;}
            Input::keep(&plan,&census).record("keep_indices",&mask);
        }
        sample_persist();
        sample_guards();
        window_cases();
        for label in ["link_window_app","split_app","source"] {
            let part=test.split_once(&format!("let {label} = r#\"")).unwrap().1.split_once("\"#;").unwrap().0;
            let plan=contract::compile(part).unwrap();
            sample(&Plan::new(&plan));
        }
        let arities=Stdlib::ALL.map(|f|char::from_digit(f.arity() as u32,10).unwrap()).iter().collect::<String>();
        assert_eq!(arities,"041111222221222111221121132224411222331222221111322511131113211");
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for path in ["tests/routes/history-commits-scalar.contract","tests/routes/history-commits-split.contract",
                     "tests/routes/cold-fragment.contract","tests/routes/private-scroll-key-row.contract",
                     "tests/routes/declared-split.contract","../apps/web-fixture/back-hint/app.contract",
                     "../apps/web-fixture/tabs/app.contract","../apps/web-fixture/routes/app.contract",
                     "pages"] {
            // "pages" is the paged feed of contract/cli/tests/pages.rs.
            let source=if path=="pages" {
                let all=include_str!("../../contract/cli/tests/pages.rs");
                all.split_once("const FEED: &str = r#\"").unwrap().1.split_once("\"#;").unwrap().0.to_string()
            } else {std::fs::read_to_string(root.join(path)).unwrap()};
            let raw=contract::compile(&source).unwrap_or_else(|why|panic!("{path}: {why:?}"));
            let plan=Plan::new(&raw);
            for action in &plan.actions {
                let code=instructions(plan.code(action.body)).collect::<Result<Vec<_>,_>>().unwrap();
                movement(&plan,&code,plan.router.map_or(u64::MAX,|v|v.0 as u64));
            }
            sample(&plan);
            if path.contains("cold-fragment") || path.contains("history-commits-scalar") || path.contains("back-hint") {
                for row in plan.bindings.iter().take(6) {
                    Input::fragments(&plan,row.expr).record("fragment_link",&[fragments::fragment_link(&plan,row.expr) as u8]);
                }
            }
            // The paged feed has resource pages; back-hint has none.
            if path.contains("back-hint") || path=="pages" {
                assert_eq!(plan.resource_pages.is_empty(),path.contains("back-hint"));
                let mut digest=Input::default();
                digest.data=plan.encode();
                digest.record("keep_digest",crate::web_keep::plan_digest12(&plan).as_bytes());
                for ids in [vec![],vec![7],vec![3,2,18]] {
                    let input=Input{m:ids.iter().map(|&i|i as u32).collect(),data:crate::web_keep::plan_digest12(&plan).into_bytes()};
                    input.record("web_keep_emit",crate::web_keep::runtime(&plan,&ids).as_bytes());
                    let rt="r.active={resource:index,request:r.request(),forced:forced.has(index)||before[index]===false};row.active=enabled?{resource:index,request:f.request(args),forced:force}:null;if(success)row.value=answer.value;row.active={resource:index,request,forced:refresh};";
                    let header="row.active={resource:index,request:row.request(),forced:!!row.force||row.enabled===false};";
                    for routed in [true,false] {
                    let mut head=header.to_string();
                    let result=crate::web_keep::wire_runtime(&plan,&ids,routed,rt.into(),&mut head);
                    let pages=!plan.resource_pages.is_empty() as u32;
                    for (which,src,answer) in [(0,rt,result),(1,header,head)] {
                        let mut args=Input::new(&[which,routed as u32,pages]);
                        args.m.extend(&input.m);
                        args.data.extend(&input.data);
                        args.data.extend(src.as_bytes());
                        args.record("keep_wire",answer.as_bytes());
                    }
                    }
                }
            }
        }
        let raw=contract::compile(include_str!("../tests/routes/history-commits-scalar.contract")).unwrap();
        let plan=Plan::new(&raw);
        use O::*;
        let cases:&[&[(O,u64)]]=&[
            &[], &[(StoreSlot,0)], &[(Jump,0)], &[(Return,0),(Pop,0)],
            &[(LoadSlot,0),(StoreSlot,0)], &[(LoadSlot,1),(StoreSlot,0)],
            &[(LoadSlot,0),(Refresh,0),(StoreSlot,0)], &[(Call,255)],
            &[(LoadSlot,0),(JumpIfNone,3),(Pop,0),(StoreSlot,0)],
            &[(LoadSlot,0),(JumpIfNone,4),(Pop,0),(LoadSlot,1),(StoreSlot,0)],
            &[(LoadSlot,0),(Jump,3),(Pop,0),(StoreSlot,0)],
            &[(LoadSlot,0),(JumpIfNone,5),(Jump,5),(Return,0),(Return,0),(StoreSlot,0)],
            &[(LoadSlot,0),(JumpIfNone,5),(Pop,0),(Jump,5),(Return,0),(Return,0)],
            &[(LoadSlot,0),(JumpIfNone,5),(Pop,0),(LoadSlot,1),(Jump,5),(StoreSlot,0)],
            &[(LoadSlot,0),(Str,0),(Call,9),(StoreSlot,0)],
            &[(LoadSlot,0),(Str,0),(Call,10),(StoreSlot,0)],
            &[(LoadSlot,0),(Call,11),(StoreSlot,0)],
            &[(List,4294967295)], &[(NativeProps,2147483648)],
        ];
        for row in cases {
            let code:Vec<_>=row.iter().enumerate().map(|(pc,&(op,id))|Instruction{pc,op,args:[id,0,0],number:0.}).collect();
            movement(&plan,&code,0);
        }
    }
    // PERSIST
    // PLAN_CASES
    fn sample_tabs(plan:&Plan) {
        let selection=crate::tab_keys::select(plan);
        use crate::{expr,projection::props};
        use exact_plan::{RegionKind,Value};
        // GUARDS
        let mut requests=Input::guards(plan);
        let role=plan.bindings.iter().any(|b|b.kind==exact_plan::BindingKind::Prop && b.id==exact_kernel_style::PropId::AccessibilityRole as u16);
        let mut expected=vec![role as u8];
        for (id,r) in plan.regions.iter().enumerate() {
            let known=plan.facts.route_arms.as_ref().is_some_and(|arms|arms.contains_key(&(id as u32)));
            expected.push((role && r.kind==RegionKind::When && !known) as u8);
        }
        requests.record("tab_guards",&expected);
        for (id,&request) in expected.clone()[1..].iter().enumerate(){
            if request==0{continue}
            let r=&plan.regions[id];
            let scope=props::site_scope(&guarded,r.parent,r.arm);
            let tag=match expr::constant(&guarded,r.subject,&scope){
                Some(Value::Bool(true))=>2,Some(Value::Bool(false))=>3,_=>1};
            requests.m[4+2*plan.bindings.len()+id*3]=tag;
            expected[id+1]=guarded.facts.route_arms.as_ref().and_then(|a|a.get(&(id as u32))).map_or(0,|&i|i as u8+2);
        }
        requests.record("tab_guards",&expected);
        let input=Input::tab(plan,&guarded);
        let mut flags=vec![selection.enabled as u8];
        flags.extend((0..plan.nodes.len()+plan.arms.len()).map(|i|selection.authored.contains(&(i as u32)) as u8));
        input.record("tab_select",&flags);
    }
    fn sample(plan:&Plan) {
        for i in 0..plan.nodes.len() {
            let (input,flags)=site_row(plan,i);
            input.record("split_site",&flags);
        }
        let policy=split::history_split_probes(plan);
        kept::sample_kept(plan);
        route_instances::sample_depths(plan);
        sample_tabs(plan);
        crate::route_scroll::history_scroll_probes(plan);
        let plain=crate::census::Census::default();
        let flags=[crate::web_persist::has_persisted_slots(plan) as u8];
        Input::persisted(plan,&plain,&[]).record("persist_slots",&flags);
        use crate::{route_window as w,route_scroll as scroll};
        for id in [None,Some(""),Some("exact.α")] {
            Input::routes(plan,id).record("window_hash",w::app_id_hash(plan,id).as_bytes());
            let origin=Some("https://site.example/</script>///");
            Input::window(plan,id,origin).record("window_emit",w::runtime(plan,id,origin).as_bytes());
        }
        let mut args=Input::new(&[plan.router.is_some() as u32,crate::commands::selected(plan).open_window as u32]);
        args.targets(plan);
        args.record("window_enabled",&[w::has_link_window(plan) as u8,w::enabled(plan) as u8]);
        for (dev,controls,embed) in [(true,false,true),(false,true,false)] {
            Input::style(plan,embed).record("split_style",split::style_for(plan,embed).as_bytes());
            Input::split(plan,dev,controls,embed,None,&policy).record("route_split_emit",split::runtime_for(plan,dev,controls,embed,None).as_bytes());
        }
        if split::selected(plan) || scroll::private_paths(plan) || plan.router.is_none() {
            for bits in [0,1,3,7,15] {
                let kinds=if bits==0 {vec![]} else {vec![0]};
                let retained=bits&2!=0;
                let task=bits&4!=0;
                let rows=(bits&4!=0,bits&8!=0);
                let input=scroll::history_scroll_input(plan,&kinds,retained,task,true,true,rows);
                let runtime=scroll::scroll_session(plan,&kinds,retained,task,true,true,rows).unwrap();
                input.record("route_scroll_emit",runtime.as_bytes());
            }
        }
        let mut mask=vec![0;plan.resources.len()];
        let census=crate::census::Census::default();
        for i in crate::web_keep::eligible_indices(plan,&census) {mask[i]=1;}
        Input::keep(plan,&census).record("keep_indices",&mask);
        for literal in [false,true] {
            let ids:Vec<_>=(0..plan.nodes.len().min(4)).collect();
            for kinds in [ids,scroll::scroll_kinds(plan)] {
                Input::selector(plan,&kinds,literal).record("scroll_selector",scroll::scroll_selector(plan,&kinds,literal).as_bytes());
            }
        }
    }
}
