
fn trial(i: u32) {
    let key = format!("{:x}{}",i, ["", "\"", "🐙", "\n", "<&'", "\0", "\\", "é"][i as usize%8]);
    let raw = i.to_le_bytes();
    let mut files = Files::from([("asset".into(),raw.to_vec()), ("routes.json".into(),vec![255])]);
    let table = (i&1==0).then_some(raw.as_slice());
    let snapshot = i&2!=0;
    let embedded = i&4!=0;
    let routes = vec![(key.clone(),key.clone()),("/".to_string(),"index.html".to_string()),
                      ("/".to_string(),key.clone())];
    let mut pages = Vec::new();
    let mut docs = BTreeSet::new();
    let last = if i%7==0 {"routes.json"} else if i%3==0 {"404.html"} else {"asset"};
    for file in ["index.html",last,"index.html"] {
        publication_files::frame(&mut pages,file,key.as_bytes());
    }
    let (actual,names)=publication_files::collect(&files,table,&routes,&pages,snapshot,embedded);
    if let Some(table)=table { files.insert("routes.json".into(),table.to_vec()); }
    if snapshot {
        files.insert("routes.json".into(),serde_json::to_vec(
            &routes.iter().cloned().collect::<BTreeMap<_,_>>()).unwrap());
    }
    for file in ["index.html",last,"index.html"] {
        if !embedded { docs.insert(file.to_string()); }
        files.insert(file.into(),key.as_bytes().to_vec());
    }
    assert_eq!(actual,files,"collect {i}");
    assert_eq!(names,docs,"documents {i}");

    let root=(i&8!=0).then_some(key.as_str());
    let mut tabs=BTreeMap::from([("absent".to_string(),false)]);
    if i%19==0 { tabs.insert("index.html".into(),i&16!=0); }
    let (actual,names)=publication_files::seal(&files,&docs,&tabs,root);
    let mut scripted=BTreeSet::new();
    for file in &docs {
        let body=files.get_mut(file).expect("a published document exists");
        if let Some(authored)=tabs.remove(file) {
            scripted.insert(file.clone());
            tab_keys::emit(body,root,authored);
        }
        if root.is_none() { body.extend_from_slice(output::DOCUMENT_END.as_bytes()); }
    }
    assert_eq!(actual,files,"seal {i}");
    assert_eq!(names,scripted,"scripted {i}");

    let edit=i&32!=0;
    let actual=publication_files::missing(&files,&key,edit,embedded);
    if !edit && !embedded {
        files.entry("404.html".into()).or_insert_with(|| {
            let mut page=projection::Page::default();
            page.html.push_str("<h1>Not found</h1>");
            (output::open_document("Not found",&key,&page,("",""),"",false)+output::DOCUMENT_END).into_bytes()
        });
    }
    assert_eq!(actual,files,"missing {i}");

    let dev=i&64!=0;
    let mut args=publication_files::Elements::default();
    let mut elements=BTreeMap::new();
    for (j,path) in ["z",&key,"z"].iter().enumerate() {
        let start=if i%11==0 {usize::MAX} else {i as usize};
        let range=Range{file:key.clone(),start,end:j,line:2,column:42};
        args.push(&key,path,&key,[start,j,2,42]);
        elements.insert(format!("{key}#{path}"),range);
    }
    let actual=args.provenance(&files,&key,dev,edit);
    if dev && !edit {
        let table=Provenance{version:1,inputs_sha256:key,elements};
        files.insert("provenance.json".into(),serde_json::to_vec(&table).unwrap());
    }
    assert_eq!(actual,files,"provenance {i}");
}

fn boundaries() {
    // The Rust consumer calls expect on a missing published document.
    let missing=BTreeSet::from(["gone".to_string()]);
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let original=std::panic::catch_unwind(||{
        Files::new().get_mut("gone").expect("a published document exists");
    }).unwrap_err();
    let candidate=std::panic::catch_unwind(||{
        publication_files::seal(&Files::new(),&missing,&BTreeMap::new(),None);
    }).unwrap_err();
    std::panic::set_hook(hook);
    let message=|e:Box<dyn std::any::Any+Send>|{
        if let Some(s)=e.downcast_ref::<String>() {s.clone()}
        else {e.downcast_ref::<&str>().unwrap().to_string()}
    };
    assert_eq!(message(original),message(candidate));
    let mut blank=publication_files::Elements::default();
    let mut elements=BTreeMap::new();
    for _ in 0..2 {
        blank.push("","","",[0;4]);
        elements.insert("#".into(),Range{file:String::new(),start:0,end:0,line:0,column:0});
    }
    let want=Provenance{version:1,inputs_sha256:"h".into(),elements};
    assert_eq!(blank.provenance(&Files::new(),"h",true,false)["provenance.json"],
        serde_json::to_vec(&want).unwrap());
    let mut dst=[0;128];
    let mut cut=[777];
    for bytes in [u32::MAX.to_le_bytes(),(u32::MAX-1).to_le_bytes(),[0;4]] {
        assert_eq!(publication::web_publication_collect(&bytes,&[],&[],&[],false,false,false,&mut cut,&mut dst).unwrap(),-3);
        assert_eq!(publication::web_publication_seal(&[],&bytes,&[],&[],false,&mut cut,&mut dst).unwrap(),-3);
        assert_eq!(publication::web_publication_missing(&bytes,&[],true,true,&mut dst).unwrap(),-3);
        assert_eq!(publication::web_publication_provenance(&bytes,&[],&[],&[],true,false,&mut dst).unwrap(),-3);
        assert_eq!(cut,[777]);
    }
    let huge=[0,0,u64::MAX,0,0,0,0];
    assert_eq!(publication::web_publication_provenance(&[],&[],&[],&huge,true,false,&mut dst).unwrap(),-3);
    // Long strings, repeated replacements, control characters and binary assets.
    let lang="&<>\"'".repeat(8192);
    let mut files=Files::new();
    let mut pages=Vec::new();
    let data:Vec<u8>=(0..=255).cycle().take(1<<20).collect();
    for key in ["", "a", "é", "a"] {
        publication_files::frame(&mut pages,key,&data);
        files.insert(key.to_owned(),data.clone());
    }
    let (actual,docs)=publication_files::collect(&Files::new(),None,&[],&pages,false,false);
    assert_eq!(actual,files);
    assert_eq!(docs.len(),3);
    let mut page=projection::Page::default();
    page.html.push_str("<h1>Not found</h1>");
    let html=output::open_document("Not found",&lang,&page,("",""),"",false)+output::DOCUMENT_END;
    let extra=publication_files::missing(&files,&lang,false,false);
    assert_eq!(extra["404.html"],html.as_bytes());
    let root="</script>\n\0".repeat(1024);
    let tabs=BTreeMap::from([("a".to_string(),true)]);
    let (actual,scripted)=publication_files::seal(&files,&docs,&tabs,Some(&root));
    tab_keys::emit(files.get_mut("a").unwrap(),Some(&root),true);
    assert_eq!(actual,files);
    assert_eq!(scripted,BTreeSet::from(["a".to_string()]));
}

fn main() {
    let mut count=0;
    for i in 0..1_000_000 {
        trial(i);
        count+=1;
    }
    boundaries();
    println!("{count}");
}
