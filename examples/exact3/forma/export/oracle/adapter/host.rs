    let pick = |pair:[String;2]| {
        let mut bytes=[0;56];
        let n=laser_forma::forma_export_host(pair[0].as_bytes(),pair[1].as_bytes(),dark,&mut bytes).unwrap();
        (n==56).then(||ColorReader(&bytes).half())
    };
