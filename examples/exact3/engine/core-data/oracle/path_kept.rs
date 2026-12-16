#[test]
fn cd_path_kept() {
    let mut b=exact_plan::builder::PlanBuilder::new(0,0);
    let ty=b.primitive(TypeKind::Number);
    let source=b.source("load",&[],ty);
    b.fetch(source,"GET","/foo","",&[],&[],"","","");
    let row=b.resource("feed","load",&[],ty,None);
    b.set_resource_keep(row);
    let p=b.plan();
    let (etag,last_modified)=kept::extract_validators(&[
        ("ETag".into(),"\r".into()),("etag".into(),"  tag ".into()),
        ("ETAG".into(),"other".into()),("last-MODIFIED".into(),"now".into())]);
    assert_eq!(etag.as_deref(),Some("tag"));
    assert_eq!(last_modified.as_deref(),Some("now"));
    for account in [None,Some("é")] {
        let mut image=kept::KeptImage{account_key:account.map(String::from),..Default::default()};
        image.entries.insert("feed".into(),kept::KeptEntry{
            key:[0x24;32],value:Value::Number(-0.),etag:etag.clone(),last_modified:last_modified.clone()});
        let mut bytes=image.encode();
        let mut expected=b"EXKP".to_vec();
        if account.is_some(){expected.extend(b"\x04\0\x02\0\xc3\xa9");}else{expected.extend(b"\x03\0");}
        expected.extend(b"\x01\0\x04\0feed");
        expected.extend([0x24;32]);
        expected.extend(b"\x03\0tag\x03\0now\x09\0\0\0");
        expected.extend(Value::Number(-0.).to_bytes());
        assert_eq!(bytes,expected);
        let read=kept::KeptImage::decode_for_account(p,&bytes,account);
        assert_eq!(read.as_ref(),Some(&image));
        assert_eq!(read.unwrap().entries["feed"].value.as_number().unwrap().to_bits(),1<<63);
        bytes.push(0);
        assert_eq!(kept::KeptImage::decode_for_account(p,&bytes,account),None);
    }
}
