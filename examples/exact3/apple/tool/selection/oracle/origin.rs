pub(super) fn cases() {
    assert_eq!(exact_plan::collection::ACCOUNT_ORIGIN_DIGEST,0xe9f77dbb023e964b);
    let root=exact_apple_tool::root();
    let fixtures=[
        "apple/tool/tests/origin/default-order/app.contract",
        "engine/origin/tests/fixtures/notebook_projected.contract",
        "session/tests/fixtures/served-products/app.contract",
        "engine/origin/tests/fixtures/mapped_served.contract",
        "engine/origin/tests/fixtures/paged_served.contract",
        "apps/notebook/app.contract",
        "contract/tests/fixtures/account/app.contract",
    ];
    for (i,path) in fixtures.iter().enumerate() {
        let cache=std::path::Path::new(ORIGIN_SCRATCH).join(format!("fixture-{i}.bin"));
        let envelope=if let Ok(bytes)=std::fs::read(&cache) {bytes} else {
            let bytes=contract::compile_path_collection_mapped(&root.join(path)).unwrap().envelope;
            std::fs::write(&cache,&bytes).unwrap();
            bytes
        };
        let envelope_result=OriginCollection::for_envelope(&envelope).map(|v|v as u32).map_err(|e|e.to_string());
        let emit=|bytes:&[u8]|{
            let answer=OriginCollection::for_envelope(bytes).map(|v|v as u32).map_err(|e|e.to_string());
            println!("{}",serde_json::json!({"origin_wire":super::hex(bytes),"answer":answer,"fixture":path}));
        };
        emit(&envelope);
        if i==0 || i==6 {
            for len in [0,3,4,11,12,15,16,17,envelope.len()-1] {emit(&envelope[..len]);}
            let mut extra=envelope.clone();
            extra.push(76);
            emit(&extra);
            for offset in [0,4,12,16] {
                let mut fault=envelope.clone();
                fault[offset]^=255;
                emit(&fault);
            }
        }
        // Include every upstream shape even if the application decoder
        // already refused its envelope, so all three checks still run.
        let decode=||exact_engine_origin::development_plan(&envelope,Admission::Open);
        let opened=decode().unwrap();
        let declaration=opened.declaration();
        let flags=[declaration.has_mapped_fields(),declaration.has_composite_key(),declaration.is_in_served_order(),
                   declaration.has_projected_order(),opened.paging().is_some(),notebook_write_stamps(&opened),
                   declaration.served.is_some()];
        let facts:u32=flags.into_iter().enumerate().map(|(j,b)|u32::from(b)<<j).sum();
        let selected=OriginCollection::for_plan(&opened);
        for mode in [OriginCollection::Flat,OriginCollection::Projected,OriginCollection::Notebook] {
            let reason=mode.check(decode().unwrap()).err().map(|e|e.to_string());
            println!("{}",serde_json::json!({"origin_fixture":path,"envelope":envelope_result,"facts":facts,"name":declaration.name,
                "selected":selected as u32,"mode":mode as u32,"constructor":mode.constructor(),
                "features":mode.features(),"reason":reason}));
        }
    }
}
