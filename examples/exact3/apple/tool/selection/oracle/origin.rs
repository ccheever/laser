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
        "apple/tool/tests/origin/write-geometry.contract",
        "write-clock",
        "timer-only",
        "account-projected",
        "wall-only",
        "order-served",
        "two-key",
        "two-key-unmapped",
        "two-key-served",
    ];
    for (i,path) in fixtures.iter().enumerate() {
        let cache=std::path::Path::new(ORIGIN_SCRATCH).join(format!("fixture-{i}.bin"));
        let envelope=if let Ok(bytes)=std::fs::read(&cache) {bytes} else {
            // Match the substitutions in build/origin_tests.rs and
            // also isolate wall reads with neither timer nor elapsed call.
            let source=match *path {
                "write-clock"|"timer-only"|"wall-only"|"account-projected"|
                "order-served"|"two-key"|"two-key-unmapped"|"two-key-served"=>{
                    let source=root.join(fixtures[match *path {"write-clock"=>0,"account-projected"=>6,
                        "order-served"|"two-key"|"two-key-unmapped"|"two-key-served"=>2,_=>5}]);
                    let dir=std::path::Path::new(ORIGIN_SCRATCH).join(path);
                    std::fs::create_dir_all(&dir).unwrap();
                    let input=std::fs::read_to_string(&source).unwrap();
                    let changed=match *path {
                        "order-served"=>input.replace("order (id)","order served"),
                        "two-key"|"two-key-unmapped"|"two-key-served"=>{
                            let sample=root.join("engine/core-link/tests/fixtures/served_two_key.contract");
                            let two=std::fs::read_to_string(sample).unwrap();
                            match *path {
                                "two-key-unmapped"=>two.replace("  title from \"/name\"\n",""),
                                "two-key-served"=>two.replace("order (org, id)","order served"),
                                _=>two,
                            }
                        }
                        "write-clock"=>input.replace("notes.add(Note(title=draft))","notes.add(Note(title=performanceNow().toString()))"),
                        "account-projected"=>input.replace("order (id)", "order (title desc)"),
                        _=>{
                            let quiet=input.replace(" + performanceNow()", "");
                            if *path=="wall-only" {quiet} else {
                                quiet.replace("  view:\n","  task closeSoon when opened != \"\" key=opened:\n    after(250, done)\n  view:\n")
                            }
                        }
                    };
                    assert_ne!(changed,input);
                    std::fs::copy(source.with_file_name("app.json"),dir.join("app.json")).unwrap();
                    std::fs::write(dir.join("app.contract"),changed).unwrap();
                    dir.join("app.contract")
                }
                _=>root.join(path)
            };
            let bytes=contract::compile_path_collection_mapped(&source).unwrap().envelope;
            std::fs::write(&cache,&bytes).unwrap();
            bytes
        };
        let envelope_result=OriginCollection::for_envelope(&envelope).map(|v|v as u32).map_err(|e|e.to_string());
        let emit=|bytes:&[u8]|{
            let answer=OriginCollection::for_envelope(bytes).map(|v|v as u32).map_err(|e|e.to_string());
            let product=super::swift_origin_registry(bytes).map_err(|e|e.to_string());
            println!("{}",serde_json::json!({"origin_wire":super::hex(bytes),"answer":answer,"fixture":path,"product":product}));
        };
        emit(&envelope);
        if i==0 || i==2 {
            let mut account=b"EXCL".to_vec();
            account.extend(exact_plan::collection::ACCOUNT_ORIGIN_DIGEST.to_le_bytes());
            account.extend(1u32.to_le_bytes());
            account.push(0);
            account.extend((envelope.len() as u32).to_le_bytes());
            account.extend(&envelope);
            emit(&account);
        }
        if i==6 {
            // Damage a valid account field without changing the table layout.
            for name in ["exactAccount","subject"] {
                let mut fault=envelope.clone();
                let id=fault.windows(name.len()).position(|v|v==name.as_bytes()).unwrap();
                fault[id]=b'Q';
                emit(&fault);
            }
        }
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
        super::typed_case(opened.plan(),Some(&opened));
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
