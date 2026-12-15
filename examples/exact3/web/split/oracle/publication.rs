#[test]
fn web_split_publications() {
    use serde_json::json;
    let mut cases=vec![];
    for (modules,library,omit) in [
        (vec![],None,false),
        (vec![("x","one")],None,false),
        (vec![("a","one"),("b","one"),("z","export function regionArm($a){}")],Some("function regionLibrary($c){}"),false),
        (vec![("a","one"),("b","two")],None,true),
    ] {
        let mut files=Files::new();
        let mut templates=BTreeMap::new();
        for &(route,source) in &modules {
            templates.insert(route,chunk(&mut files,source));
        }
        let manifest=serde_json::to_string(&templates).unwrap();
        let text=format!("const regionPaths={manifest};{}",runtime(library));
        let address=chunk(&mut files,&text);
        let paths=templates.values().cloned().collect::<String>()+&address;
        let mut integrity:BTreeMap<_,_>=files.keys().map(|path|
            (format!("/{path}"),format!("sha256-{}",cold::digest(path)))).collect();
        if omit {integrity.remove(&format!("/{}",templates.values().next().unwrap()));}
        let map=cold::Map::new(integrity,None);
        let mut attachments=crate::chunk_api::ImportMap::default();
        map.attach(&mut attachments,"test",0);
        let armed=modules.iter().map(|(_,s)|s.contains(super::data_arms::ARM_EXPORT)).collect::<Vec<_>>();
        cases.push(json!(["publish",modules,library,omit,paths,text,map.markup,attachments["test"].1,armed]));
    }
    for (templates,patterns,documents) in [
        (vec![],vec![],vec![]),
        (vec![("x","a.js")],vec![("x","/")],vec![("index.html","x")]),
        (vec![("z","b.js"),("α","a.js")],vec![("z","ignored"),("α","/α"),("z","/\n\"")],
         vec![("β","z"),("α","z"),("β","α")]),
    ] {
        let urls=templates.iter().map(|(k,v)|(k,format!("/{v}"))).collect::<BTreeMap<_,_>>();
        let paths=patterns.iter().copied().collect::<BTreeMap<_,_>>();
        let entries=documents.iter().map(|(file,route)|(file,json!({
            "template":urls[route],"press":false,"route":route
        }))).collect::<BTreeMap<_,_>>();
        let value=json!({"templates":urls,"patterns":paths,"continuation":"/r.js",
            "press":null,"shared_url":null,"entries":entries,"data":true});
        let expected=if entries.is_empty() {String::new()} else {value.to_string()};
        cases.push(json!(["census",templates,patterns,documents,expected]));
    }
    std::fs::write(std::env::var("SPLIT_PUBLICATIONS").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
