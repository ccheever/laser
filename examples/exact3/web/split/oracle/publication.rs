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
    std::fs::write(std::env::var("SPLIT_PUBLICATIONS").unwrap(),serde_json::to_vec(&cases).unwrap()).unwrap();
}
