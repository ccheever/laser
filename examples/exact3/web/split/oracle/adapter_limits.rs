#[test]
fn adapter_limits() {
    let max=u32::MAX as usize;
    assert_eq!(super::split_growth(max/2).unwrap(),max-1);
    assert_eq!(super::split_growth(max/2+1).unwrap(),max);
    assert_eq!(super::split_growth(max-1).unwrap(),max);
    assert!(super::split_growth(max).is_err());
    let mut sizes=vec![];
    let answer=super::split_write(1,|bytes|{
        sizes.push(bytes.len());
        if bytes.len()<100 {return Ok(-1)}
        bytes[0]=b'x';
        Ok(1)
    }).unwrap();
    assert_eq!(answer,"x");
    assert_eq!(sizes,[64,128]);
    let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/route-loading/stack-routes/app.contract");
    let (mut raw,_)=contract::compile_path_mapped_with_omissions(&path,false).unwrap();
    let index=raw.routes.iter().position(|r|!r.notfound).unwrap();
    raw.routes[index].parent=Some(exact_plan::RoutesId(index as u32));
    assert_eq!(chain(&Plan::new(&raw),index),Err("split chain error -3".to_string()));
}
