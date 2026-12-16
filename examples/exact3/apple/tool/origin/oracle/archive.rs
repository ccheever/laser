#[test]
fn harvest_origin_vectors_archive(){
    use std::os::unix::ffi::OsStrExt;
    let source=root().join("contract/tests/fixtures/account/app.contract");
    let compiled=contract::compile_path_collection_mapped(&source).unwrap();
    let record=PathBuf::from(std::env::var_os("ORIGIN_RECIPE").unwrap());
    let dir=record.parent().unwrap().join("out");
    let mut rows=Vec::new();
    for i in 0..36 {
        let target=match i{32=>"missing",33=>"error",_=>"aarch64-apple-darwin"};
        let mut output=dir.clone();
        if i==35 {output.push(std::ffi::OsStr::from_bytes(b"\xff"))}
        let envelope=if i==34 {&[][..]} else {&compiled.envelope[..]};
        if record.exists(){fs::remove_file(&record).unwrap()}
        let value=build_target_origin_archive_with_options(&output,target,(i&1!=0).then_some("13.0"),
            envelope,i&2!=0,if i&1==0 {"rust"}else{"rust-vectors-admission"},i&4!=0,i&8!=0,i&16!=0,i&4!=0)
            .map_err(|e|e.to_string());
        assert_eq!(value.is_ok(),i<32,"case {i} {value:?}");
        assert_eq!(record.exists(),i<34);
        let observed=fs::read_to_string(&record).ok();
        rows.push(serde_json::json!([observed,value]));
    }
    let out=PathBuf::from(std::env::var_os("ORIGIN_VECTORS").unwrap());
    fs::write(out.with_extension("archive"),serde_json::to_vec(&rows).unwrap()).unwrap();
}

#[test]
fn harvest_origin_vectors_adapters(){
    let app=root().join("contract/tests/fixtures/account");
    let selected=account_origin::selected(&app).unwrap().unwrap();
    let mut h=String::new();
    let mut s=String::new();
    identifiers(&mut h,&mut s);
    let out=PathBuf::from(std::env::var_os("ORIGIN_VECTORS").unwrap());
    let (_,argv)=command(out.parent().unwrap().parent().unwrap(),"t",("rust","inputs"),(false,OriginCollection::Flat,false)).unwrap();
    let mut paths=vec![];
    for sim in [false,true] {
        startup(&mut h,&mut s,&mut paths,sim,false,Some(Probe{name:"empty",source:Path::new("")}),None);
    }
    let dir=out.parent().unwrap().parent().unwrap().join("out");
    let (_,o)=origin::compile_for_build(&app.join("app.contract"),origin::Target::Standalone(&app,false),false,
        |errors|contract::format_compile_errors(&errors).into()).unwrap();
    let account=product_archive(&dir,"error","rust","shown",(false,&o.unwrap(),false)).unwrap_err();
    let ordinary=archive(&dir,"missing","rust","inputs",(false,OriginCollection::Flat,false)).unwrap_err();
    let mut auth=contract::Manifest::read(&app).unwrap().auth().unwrap().unwrap();
    auth.secret="secret🌲".repeat(8193);
    let mut other=auth.secret.clone();
    other.replace_range(0..1,"S");
    let kept=[other.clone(),auth.secret.clone(),other];
    let record=account_origin::record(&auth,&kept).unwrap();
    let answer=serde_json::json!([selected,h,s,argv,paths,account.to_string(),ordinary.to_string(),record]);
    fs::write(out.with_extension("adapters"),serde_json::to_vec(&answer).unwrap()).unwrap();
}
