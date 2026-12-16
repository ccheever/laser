// Filesystem-only probe of the actual Simulator::tree_in. This value owns
// no processes, bundles or device. Never dispatch a simulator operation.
#[cfg(test)]
pub(crate) fn access_tree_inputs() {
    let device = Simulator {
        id: String::new(), owns_device:false, pids:Vec::new(),
        bundles:Mutex::new(Vec::new()), name:String::new(), pin:pin(),
    };
    let dir=tempfile::tempdir().unwrap();
    for name in access_documents() {
        let names = stale_names(name);
        for text in [r#"{"failures":[],"steps":[]}"#,r#"{"failures":["second","first"],"comparisons":3}"#,
                     r#"{"steps":[{"retained":8,"visits":8},{"retained":64,"visits":64}]}"#, "[}"] {
            let evidence=root().join("target/skelios/evidence").join(name);
            if evidence.exists() {fs::remove_file(&evidence).unwrap();}
            fs::write(dir.path().join(name),text).unwrap();
            let observed=device.tree_in(dir.path(),name,1);
            let error=match observed {
                Ok(value)=>{
                    assert_eq!(value,serde_json::from_str::<Value>(text).unwrap());
                    assert_eq!(fs::read(&evidence).unwrap(),text.as_bytes());
                    None
                },
                Err(e)=>{
                    assert!(!evidence.exists());
                    Some(e.to_string())
                }
            };
            println!("ACCESS_TREE {}",serde_json::json!([names,text,error]));
        }
    }
}
