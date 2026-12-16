#[test]
fn harvest_origin_vectors() {
    use serde_json::json;
    use OriginCollection::{Flat,Projected,Notebook};
    let mut rows = Vec::new();
    let app = root().join("contract/tests/fixtures/account");
    let (_, candidate) = origin::compile_for_build(
        &app.join("app.contract"), origin::Target::Standalone(&app, false), false,
        |errors| contract::format_compile_errors(&errors).into()).unwrap();
    for account in [false,true] {
        let origin = candidate.as_ref().filter(|_| account);
        assert_eq!(origin.is_some(),account);
        for enabled in [false,true] {
            rows.push(json!(["transport",[enabled,account],account_origin::transport(enabled,origin)]));
        }
        let mut args=Vec::new();
        account_origin::link(&mut args,account,origin,true).unwrap();
        rows.push(json!(["auth_link",[account],args.join("\0")]));
        let bundle=tempfile::tempdir().unwrap();
        let compiled=contract::compile_path_collection_mapped(&app.join("app.contract")).unwrap();
        let (_,mut value)=origin::Origin::select(&app,origin::Target::Standalone(&app,false),compiled,|_| None).unwrap();
        value.account=origin.and_then(|v|v.account.clone());
        rows.push(json!(["view_prefix",[account],value.view_prefix()]));
        let mut args=Vec::new();
        link(&mut args,(bundle.path(),"example",false),&value).unwrap();
        assert_eq!(fs::read(bundle.path().join(RESOURCE)).unwrap(),value.envelope);
        rows.push(json!(["start_arg",[account],args.join("\0")]));
    }
    let mut header=String::new();
    let mut swift=String::new();
    identifiers(&mut header,&mut swift);
    for (i,asset) in [account_origin::C_HEADER,account_origin::DELIVERY_HOOKS,RESOURCE,START,account_origin::START,&header,&swift,ARCHIVE].iter().enumerate(){
        rows.push(json!(["assets",[i],asset]));
    }
    let mut auth=contract::Manifest::read(&app).unwrap().auth().unwrap().unwrap();
    let record=account_origin::record(&auth,&[]).unwrap();
    let compiled=contract::compile_path_collection_mapped(&app.join("app.contract")).unwrap();
    let ((_,registry),_)=crate::selection::swift_origin_registry(&compiled.envelope).unwrap();
    let with_id=registry+&swift+"let kept = 1\n";
    for bits in 0..10 {
        let (sim,clock,probe)=(bits&1!=0,bits&2!=0,bits&4!=0);
        let account=bits>=8;
        let mut h=String::new();
        let mut s=match bits {
           8=>"\r\nlet exact_session_open = old\r\n@_cdecl(\"exact_apple_origin_product_links\")\nouter {\n}\nlast\r",
           9=>&with_id,
           _=>"",
        }.to_string();
        let orig=s.clone();
        let mut sources=vec![];
        let instrument=Probe{name:"probe",source:Path::new("injection.swift")};
        let data=match bits{8=>"é\u{301}\t\\\"\n",9=>&record,_=>""};
        startup(&mut h,&mut s,&mut sources,sim,clock,probe.then_some(instrument),account.then_some(data));
        let mut parts=vec![h,s];
        parts.extend(sources.iter().map(|p|p.strip_prefix(root()).unwrap_or(p).display().to_string()));
        parts.resize(4,String::new());
        for (i,part) in parts.iter().enumerate(){
            rows.push(json!(["startup",[i,account,sim,clock,probe,orig,data,"injection.swift"],part]));
        }
    }
    let dir=tempfile::tempdir().unwrap();
    let bundle=dir.path().join("Hello.app");
    for id in ["org.exact.<bad>&","org.exact.\"q\"","org.exact.it's","org exact","","_", "é", "a/b","[",":","\n"]{
        let err=account_origin::entitle(&mut vec![],&bundle,id).unwrap_err();
        rows.push(json!(["entitlement",[4,id,"",""],err.to_string()]));
    }
    for probe in ["","A","abc_","abc.","é","0/",":","@","[","{"]{
        let err=build_probe(probe,&app).unwrap_err();
        rows.push(json!(["product_error",[3,"",""],err.to_string()]));
    }
    for (cat,piece) in [("bad","shown"),("rust","wrong"),("","inputs")] {
        let err=command(&app,"t",(cat,piece),(false,Flat,false)).unwrap_err();
        rows.push(json!(["product_error",[4,cat,piece],err.to_string()]));
    }
    let release=build(Options{reference:true,development:false,simulator:false}).unwrap_err();
    rows.push(json!(["product_error",[2,"",""],release.to_string()]));
    for (i,col) in [Flat,Projected,Notebook].into_iter().enumerate(){
        for timer in [false,true] {
            for probe in [false,true] {
                for private in [false,true] {
                    let home=product_directory("simulator-notebook-origin-probes");
                    let dir=archive_directory(Path::new("product"),private.then_some(Path::new("shared")),probe,(col,timer));
                    let expected=dir.to_str().unwrap().replace(home.to_str().unwrap(),"probes");
                    rows.push(json!(["directory",[i,timer,probe,private,"product","shared","probes",""],expected]));
                }
                for bits in [0,1,2,4,7,8,15] {
                    let (literal,appkit,debug)=(bits&1!=0,bits&2!=0,bits&4!=0);
                    let mut flags=vec![];
                    if bits&8!=0 { catalogue_flags(&mut flags,"rust-vectors-admission",true); }
                    let loan=flags.join("\0");
                    let mut args=rust_archive_in("triple","output","exact-apple-origin");
                    if probe {args.extend(strings(&["--features","startup-probe"]));}
                    args.extend(strings(col.features()));
                    if timer {args.extend(strings(&["--features","timer"]));}
                    if debug {args.extend(strings(&["--config","profile.release.debug=\"line-tables-only\""]));}
                    if literal {flags.extend(["--cfg","exact_no_scene_colours"]);}
                    if appkit {flags.extend(["--cfg","exact_host_appkit"]);}
                    push_rustflags(&mut args,&flags);
                    args.push("--message-format=json-render-diagnostics".into());
                    rows.push(json!(["command",[i,probe,timer,debug,literal,appkit,"triple","output",loan],args.join("\0")]));
                }
            }
        }
    }
    let mut seed=409;
    let original=auth.client_id.clone();
    for i in 0..40u32 {
        seed=(seed*97+3)%1021;
        auth.client_id=match i {
            0=>original.clone(), 1=>"legit\ncom.hijack.example:/cb".into(),
            2=>"legit\rcom.hijack.example:/cb".into(),3=>"legit\0id".into(),
            4=>"\u{7f}".into(),5=>"\u{80}".into(),6=>"\u{9f}".into(),7=>"\u{a0}".into(),
            _=>format!("client-{}{}",seed,char::from_u32(seed).unwrap()),
        };
        if i==10 {auth.scopes.clear();}
        let kept=match i {
            0=>vec!["notes.key".to_owned(),auth.secret.clone()],
            11=>vec!["a".to_owned(),"a".into(),auth.secret.clone(),"a".into(),"b".into(),"a".into()],
            12=>vec!["keep\r".into()], _=>vec![],
        };
        let mut fields=vec![&auth.issuer,&auth.authorization_endpoint,&auth.token_endpoint,&auth.client_id,&auth.callback,&auth.secret];
        fields.extend(auth.scopes.iter().chain(&kept));
        let mut cuts=vec![0];
        let mut data=String::new();
        for f in fields {data+=f;cuts.push(data.len());}
        let result=match account_origin::record(&auth,&kept) {
            Ok(value)=>json!(value),
            Err(e)=>{
                rows.push(json!(["account_message",[6,0,"",""],e]));
                json!(-9223372036854775806i64)
            }
        };
        rows.push(json!(["record",[data,cuts,auth.scopes.len()],result]));
    }
    for (i,m) in [Err("malformed!".to_owned()), contract::Manifest::read(dir.path())].into_iter().enumerate(){
        let Ok(manifest)=m else {continue};
        let why=account_origin::select(Ok(manifest),&[],&compiled.plan).unwrap_err();
        rows.push(json!(["account_message",[4,0,compiled.plan.declaration().name,""],why]));
        let _=i;
    }
    let why=account_origin::select(Err("bad".into()),&[],&compiled.plan).unwrap_err();
    rows.push(json!(["account_message",[2,0,compiled.plan.declaration().name,"bad"],why]));
    let why=account_origin::select_in(contract::Manifest::read(&app),&[],&compiled.plan,true).unwrap_err();
    rows.push(json!(["account_message",[5,1024,compiled.plan.declaration().name,""],why]));
    let (_,text,span)=compiled.map.collection_source().unwrap();
    for text in [text,"","\u{feff}collection 🌲\n","x\n\nçø\r\nz","\n"]{
        for (line,col,last) in [(span.line,span.col,span.end_col),(0,1,4),(1,0,0),(1,3,2),(1,2,5),(2,1,77),(3,2,4),(1,u32::MAX,u32::MAX)]{
            let mut point=span;
            point.line=line; point.col=col; point.end_col=last;
            let value=contract::edits::span_byte_range(text,point).map_or(u64::MAX,|(a,b)|a as u64|((b as u64)<<32));
            rows.push(json!(["range",[text,line,col,last],value]));
        }
    }
    for (tag,target) in [(1,origin::Target::Resident),(2,origin::Target::Core)]{
        let compiled=contract::compile_path_collection_mapped(&app.join("app.contract")).unwrap();
        let err=origin::Origin::select(Path::new("file"),target,compiled,|_|None).err().unwrap();
        rows.push(json!(["message",[tag+2,0,false,"file","notes",""],err.to_string()]));
    }
    let failure=candidate.unwrap().window_refusal(&app);
    let Failure::Findings(items)=failure else{panic!()};
    rows.push(json!(["message",[6,0,true,"file","notes",""],items[0].message]));
    fs::write(std::env::var_os("ORIGIN_VECTORS").unwrap(),serde_json::to_vec(&rows).unwrap()).unwrap();
}
