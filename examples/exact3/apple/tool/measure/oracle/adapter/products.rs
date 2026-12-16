    let mut pending=vec![];
    for &app in products {
        let data=&evidence[app];
        let rows=data["ledger"].as_object().and_then(|obj|{
            let mut wire=Vec::new();
            for (key,value) in obj {
                framed(&mut wire,key.as_bytes());
                wire.extend(value.as_u64()?.to_le_bytes());
            }
            Some(wire)
        });
        pack_product(&mut pending,app,data["executable_bytes"].as_u64(),data["bundle_bytes"].as_u64(),rows);
    }
    let result=assess(&recorded,&pending)?;
    failures.extend(result.failures);
    advice.extend(result.advice);
