    let mut decoded=vec![0;response.stdout.len()];
    let mut ends=[0;3];
    let n=crate::k_ts_reply::cli_command_ts_reply(&response.stdout,&mut decoded,&mut ends).unwrap();
    if n==-2 {
        // Until the public Serde error path is available in K, use
        // exactly the pinned implementation to diagnose non-Ok results.
        DRIVER_ERROR
        unreachable!("K refused a valid TypeScript success");
    }
    assert!(n>=0);
    let count=n as u32;
    let [bundle_end,manifest_end,hex_end]=ends.map(|v|v as usize);
    let hex=if count>=3 { &decoded[manifest_end..hex_end] } else { &[] };
    let mut bytes=vec![0;hex.len()/2];
    let mut error=[0;256];
    let mut size=[0];
    let n=crate::k_ts::cli_command_ts_build(count,hex,&mut bytes,&mut error,&mut size).unwrap();
    if n==-2 {
        return Err(io_error(String::from_utf8(error[..size[0] as usize].to_vec()).unwrap()));
    }
    assert!(n>=0);
    let bytecode=(n>0).then_some(bytes);
    decoded.truncate(manifest_end);
    let manifest=String::from_utf8(decoded.split_off(bundle_end)).unwrap();
    let bundle=String::from_utf8(decoded).unwrap();
