use crate::adapter::k;
fn node_types(plan:&Plan)->Vec<u8>{plan.nodes.iter().map(|n|n.node_type).collect()}
pub(crate) fn selected(plan:&Plan)->bool{
    k::mac_web_find(&node_types(plan),NodeType::WebView as u8,0).unwrap()!=0
}
pub(crate) fn documents(plan:&Plan,app:&Path,origin:bool)->Result<Vec<(usize,String)>,String>{
    let nodes=node_types(plan);
    let mut schema=vec![PropId::Src as u32,PropId::Sandbox as u32];
    for key in ["partition","zoom","name","appleAllowsBackForwardNavigationGestures",
                "appleAllowsMagnification","appleInactiveSchedulingPolicy"]{
        schema.push(PropId::from_name(key).map_or(u32::MAX,|p|p as u32));
    }
    let mut state=[0;3];
    let mut reply=0;
    let mut docs=Vec::new();
    let mut root=std::path::PathBuf::new();
    let mut path=std::path::PathBuf::new();
    let mut src="";
    let mut detail=String::new();
    let mut body=String::new();
    let refuse=|reason:&str|format!("macOS iframe {reason}. Use a bundled HTML file or a data:text/html source with sandbox=\"\" in a native Core app.");
    loop{
        let action=k::mac_web_step(&nodes,NodeType::WebView as u8,origin,reply,src.as_bytes(),&mut state).unwrap();
        reply=match action{
            0=>return Ok(docs),
            1=>match app.canonicalize(){
                Ok(p)=>{root=p;1},Err(e)=>{detail=e.to_string();2}
            },
            2=>if root.join("delivery.json").is_file(){1}else{2},
            3=>{
                let node=plan.nodes.iter().nth(state[1] as usize-1).unwrap();
                let bindings=node.bindings.iter().map(|i|plan.binding(i)).collect::<Vec<_>>();
                let ids=bindings.iter().map(|b|if b.kind==BindingKind::Prop{b.id as u32}else{u32::MAX}).collect::<Vec<_>>();
                let mut selected=[0;2];
                let tag=k::mac_web_bindings(node.handlers.iter().next().is_some(),&ids,&schema,&mut selected).unwrap();
                if tag!=0 {tag} else {
                    let literal=|index:u32|index.checked_sub(1).and_then(|i|literal_string(plan,bindings[i as usize].expr));
                    let url=literal(selected[0]);
                    let sandbox=literal(selected[1]);
                    src=url.unwrap_or_default();
                    k::mac_web_source(sandbox.is_some(),sandbox.unwrap_or_default().as_bytes(),selected[0]!=0,url.is_some()).unwrap()
                }
            },
            4=>match root.join(&src[state[2] as usize..]).canonicalize(){
                Ok(p)=>{path=p;if path.starts_with(&root){1}else{3}},
                Err(e)=>{detail=e.to_string();2}
            },
            5=>if path.is_file(){1}else{2},
            6=>match fs::read_to_string(&path){
                Ok(text)=>{body=text;1},Err(e)=>{detail=e.to_string();2}
            },
            7=>{docs.push((state[1] as usize,std::mem::take(&mut body)));1},
            10=>return Err(format!("macOS iframe app directory: {detail}")),
            11=>return Err(refuse("requires native Core")),
            12=>return Err("macOS iframe documents must ship with their plan. Remove delivery.json and distribute a new app bundle when the document changes.".into()),
            13=>return Err(refuse("cannot host guest event handlers")),
            14=>return Err(refuse("cannot use browser or partition settings")),
            15=>return Err(refuse("requires an explicit empty sandbox")),
            16=>return Err(refuse("requires a source")),
            17=>return Err(refuse("requires a local HTML file inside the app directory")),
            18=>return Err(refuse(&format!("cannot read {src:?} ({detail})"))),
            19=>return Err(refuse("must resolve to a file inside the app directory")),
            20=>return Err(refuse(&format!("requires UTF-8 HTML at {src:?} ({detail})"))),
            _=>panic!("malformed web request")
        };
    }
}

pub(crate) fn bundle(docs:&[(usize,String)],resources:&Path)->Result<(),String>{
    let root=resources.join("WebViews");
    let mut state=[0;2];
    let mut name=[0;25];
    let keys=docs.iter().map(|row|row.0 as u64).collect::<Vec<_>>();
    let mut io=Ok(());
    loop{
        let n=k::mac_web_bundle(&keys,io.is_ok(),&mut state,&mut name).unwrap();
        io=match n {
            -3=>return Ok(()),
            -1=>return io.map_err(|e:std::io::Error|e.to_string()),
            0=>fs::create_dir_all(&root),
            1..=25=>fs::write(root.join(std::str::from_utf8(&name[..n as usize]).unwrap()),&docs[state[1] as usize].1),
            _=>panic!("malformed bundle request")
        }
    }
}
