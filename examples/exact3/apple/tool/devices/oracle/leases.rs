fn leases() {
    use exact_apple_tool::simulator::{claim_lease,record_lease};
    let tmp=tempfile::tempdir().unwrap();
    let path=tmp.path().join("lease.json");
    for (holder,device) in [("team",None),("a\n\"b",Some("device-1")),("☃",Some(""))] {
        record_lease(&path,holder,device).unwrap();
        let original=std::fs::read_to_string(&path).unwrap();
        let mut v:serde_json::Value=serde_json::from_str(&original).unwrap();
        assert_eq!(v["pid"],std::process::id());
        let clock=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
        assert!((clock+3599..=clock+3600).contains(&v["expires"].as_u64().unwrap()));
        assert_eq!(original,v.to_string());
        // Normalize only nondeterministic fields in the captured frame.
        v["pid"]=json!(42);
        v["expires"]=json!(3700);
        println!("{}",json!(["lease",holder,device,v.to_string()]));
    }
    for content in [b"holding\n".as_slice(), &[0xff]] {
        std::fs::write(&path,content).unwrap();
        let error=claim_lease(&path,"new").unwrap_err();
        let os=std::fs::OpenOptions::new().write(true).create_new(true).open(&path).unwrap_err().to_string();
        let normalized=error.replace(path.to_str().unwrap(),"work").replace(&os,"exists");
        assert_eq!(std::fs::read(&path).unwrap(),content);
        println!("{}",json!(["claim",std::str::from_utf8(content).ok(),normalized]));
    }
}
