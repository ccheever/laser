    let admitted=exact_core_link::DYNAMIC.admit(plan);
    let error=admitted.is_err();
    let (keys,counts):(Vec<_>,Vec<_>)=match admitted {
        Ok(a)=>a.missing.into_iter().map(|(key,n)|(key,n as u64)).unzip(),
        Err(e)=>(vec![e],vec![]),
    };
    let mut values=vec![0;keys.len()];
    let n=k::cc_missing(error,&counts,&mut values).unwrap();
    assert_eq!(n as usize,keys.len());
    keys.into_iter().zip(values.into_iter().map(|v|v as usize)).collect()
