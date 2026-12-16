// Each section is appended only to its corresponding scratch module.
// module assets
#[test]
fn audit_reply_tables() {
    let mut keys=BTreeMap::new();
    for (i,key) in ["app.js","app.js.map","index.html"].iter().enumerate() {
        keys.insert((*key).to_owned(),Blob{bytes:i as u64,sha256:[0;32]});
    }
    for limit in [4,100] {
        let table=Installed::new(keys.clone(),limit);
        for key in ["app","app.js","app.js.map","app.js.map1","index.html","zzz"] {
            assert_eq!(table.lookup(key.as_bytes(),3),keys.get(key).copied());
        }
    }
}
#[test]
fn audit_reply_seek_generated() {
    use std::io::{Cursor,Seek,SeekFrom::*};
    let mut seed=0x8c17_513b_091e_2c45u64;
    let mut next=|| {
        seed^=seed<<13;
        seed^=seed>>7;
        seed^=seed<<17;
        seed
    };
    let mut a=Asset{data:vec![0;64],position:[0]};
    let mut totals=[0usize;3];
    let mut refused=[0usize;3];
    for i in 0..1_000_000 {
        let n=next()%65;
        a.data.resize(n as usize,0);
        let at=match i%5 { 0=>0,1=>n,2=>u64::MAX,_=>next() };
        let d=match i%8 { 0=>-(n as i64),1=>-1-(n as i64),2=>i64::MIN,
            3=>i64::MAX,4=>0,_=>next() as i64 };
        let k=i%3;
        let op=[Start(d as u64),Current(d),End(d)][k];
        let mut reference=Cursor::new(&a.data[..]);
        reference.set_position(at);
        let result=|r:std::io::Result<u64>| r.map_err(|e|(e.kind(),e.to_string()));
        let want=result(reference.seek(op));
        let end=reference.position();
        a.position[0]=at;
        let got=result(a.seek(op));
        assert_eq!((&got,a.position[0]),(&want,end),"{i} {op:?} len={n} at={at}");
        totals[k]+=1;
        refused[k]+=got.is_err() as usize;
    }
    assert_eq!(refused[0],0);
    for k in 1..3 { assert!(refused[k]>0 && refused[k]<totals[k]); }
    std::fs::write(std::env::var_os("DELIVERY_SEEK_COUNTS").unwrap(),
        format!("[{totals:?},{refused:?}]")).unwrap();
}
// module collection
#[test]
fn audit_reply_sweep_pages() {
    let mut kept=Kept::default();
    kept.extend_pages([[1;32],[2;32],[1;32],[3;32],[4;32]].into_iter(),2).unwrap();
    for i in 0..=5 {
        let name=crate::encode_hex([i;32]);
        assert_eq!(kept.unreferenced(name.as_bytes()),(i==0 || i==5) as u32);
    }
    assert_eq!(kept.unreferenced(b"other"),0);
}
// module directory
#[test]
fn audit_reply_flag_use() {
    let (open,mode)=flags(3,false);
    assert_eq!(open,OFlags::RDONLY);
    assert_eq!(mode.as_raw_mode(),448);
    let (open,_)=flags(1,false);
    assert!(open.contains(OFlags::NOFOLLOW|OFlags::DIRECTORY|OFlags::CLOEXEC));
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("created");
    assert_eq!(checked_ancestors(dir.path()).unwrap(),dir.path());
    drop(create_leaf(&path,5,true).unwrap());
    assert!(create_leaf(&path,5,true).is_err());
    assert!(checked_ancestors(&path).is_err());
}
// module record
#[test]
fn audit_reply_checkpoint() {
    let dir=tempfile::tempdir().unwrap();
    let path=dir.path().join("checkpoint");
    write_checkpoint(&path,b"7",b"1").unwrap();
    let reply=document::<u64>(1,&path,1024,None,None,|_|[0;32]).unwrap();
    assert_eq!(reply.decoded,Some(7));
    assert!(write_checkpoint(&path,&serde_json::to_vec(&"a".repeat(CHECKPOINT_BYTES)).unwrap(),b"1").is_err());
}
// module boot
#[test]
fn audit_reply_stability() {
    assert!(inside_window(2,2));
    assert!(!inside_window(2,1));
}
// module evolution
#[test]
fn audit_reply_reads() {
    let range=VersionRange::new(1,2);
    assert!(range.is_valid());
    assert!(range.reads(2));
    assert!(!range.reads(3));
}
// module host
#[test]
fn audit_reply_termination() {
    assert_eq!(prior_from_boot_id(0),PriorTermination::Unknown);
    assert_eq!(prior_from_boot_id(1),PriorTermination::OsTermination(BootId(1)));
    assert!(exact_trust::valid_origin_url("https://updates.example/app",true));
    assert!(!exact_trust::valid_origin_url("",true));
}
// module integration
#[test]
fn audit_reply_launch_input() {
    let f=Fixture::new();
    let b:DeliveryBootstrap=serde_json::from_value(bootstrap_value(&f)).unwrap();
    let base=f.dir.path();
    let root=base.join("from-bootstrap");
    let cfg=b.into_host_config("from-config".into(),f.embedded.directory.clone(),common::schema(),BTreeMap::new());
    let json=serde_json::to_vec(&cfg).unwrap();
    let session=HostSession::launch_json_in(&json,base,PriorTermination::Unknown).unwrap();
    assert_eq!(session.active_release(),ActiveRelease::Embedded);
    assert!(base.join("from-config/record.json").exists());
    drop(session);
    let b=serde_json::to_vec(&b).unwrap();
    let s=HostSession::launch_bootstrap_assets_json(&b,root.clone(),f.embedded.directory.clone(),b"",PriorTermination::Unknown).unwrap();
    assert_eq!(s.active_release(),ActiveRelease::Embedded);
    assert!(root.join("record.json").exists());
}
#[test]
fn audit_reply_signed_bundle() {
    let fixture=Fixture::new();
    let mut session=launch(&fixture);
    let plan=b"new plan";
    let update=fixture.signed(1,&fixture.manifest(&[("main.plan",plan)]));
    let blobs=BTreeMap::from([(common::blob(plan).sha256,plan.to_vec())]);
    assert_eq!(session.stage_and_activate(update.input(),&blobs,||Some(NOW)).unwrap().sequence,1);
}
}
// module faults
#[test]
fn audit_reply_rendering() {
    let a=SymbolArchive{bundle_digest:"a".into(),binary_digest:"b".into(),
        plan_sites:BTreeMap::new(),ibex_offsets:BTreeMap::new(),
        rust_files:BTreeMap::new(),game_sites:BTreeMap::new()};
    let mut rec=FaultRecord{
        identity:ReleaseIdentity{release_id:"id".into(),binary_digest:"b".into(),
            bundle_digest:"a".into(),platform:"p".into(),target_arch:"arm".into()},
        timestamp_ms:0,fault:FaultKind::IbexBytecode{module_id:1,
            bytecode_offsets:vec![],error_code:"xyz".into()}};
    assert_eq!(symbolicate(&rec,&a).unwrap().summary,"ibex3 exception xyz");
    rec.fault=FaultKind::ContractPlanSite{site_id:43,refusal_code:"E".into()};
    assert!(matches!(symbolicate(&rec,&a),Err(SymbolicationError::UnknownSite(s)) if s=="plan site 43"));
}

// module lib
#[test]
fn audit_reply_large_path() {
    let mut name="x".repeat(16*1024*1024-1);
    name.push('\u{a0}');
    assert!(check_asset_path(&name).is_ok());
    name.pop();
    name.push('\u{9f}');
    assert!(matches!(check_asset_path(&name),Err(Error::AssetPath(s)) if s==name));
    name.pop();
    name.push_str("/..");
    assert!(matches!(check_asset_path(&name),Err(Error::AssetPath(s)) if s==name));
}
