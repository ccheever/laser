    // Filesystem reads stay with the loader. K receives canonical byte
    // paths so that it can also reject non-UTF8 relative names.
    let mut data=Vec::new();
    let mut keys=std::collections::BTreeMap::new();
    let mut id=|s:&[u8]|*keys.entry(s.to_vec()).or_insert_with(||{
        let p=u32::try_from(data.len()).unwrap();
        data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        data.extend_from_slice(s);
        p
    });
    assert_eq!(id(app.as_os_str().as_encoded_bytes()),0);
    let changed=id(app.join("app.contract").as_os_str().as_encoded_bytes());
    let mut pkg=vec![];
    let mut own=vec![];
    for (list,rows) in [(&graph.packages,&mut pkg),(&graph.owners,&mut own)] {
        for p in list {
            rows.extend([id(p.name.as_bytes()),id(p.version.as_bytes()),
                         id(p.root.as_os_str().as_encoded_bytes()),id(p.manifest.as_os_str().as_encoded_bytes())]);
        }
    }
    for path in packages {
        pkg.extend([0,0,id(path.as_os_str().as_encoded_bytes()),0]);
    }
    let mut input=vec![];
    for s in &graph.sources {
        let named=s.path.ancestors().skip(1).take_while(|d|d.starts_with(&app)&&*d!=app)
            .any(|d|std::fs::read_to_string(d.join("package.json")).ok()
                .and_then(|t|serde_json::from_str::<Value>(&t).ok()).is_some_and(|m|crate::forma_ops::optional(&m,"name").is_ok_and(|name|name.is_some())));
        input.extend([id(s.path.as_os_str().as_encoded_bytes()),u32::from(!matches!(s.origin,contract::Origin::App)),named as u32]);
    }
    let watch:Vec<_>=graph.consulted.iter().map(|path|id(path.as_os_str().as_encoded_bytes())).collect();
    let failures:Vec<_>=graph.errors.iter().map(|e|id(e.id.as_bytes())).collect();
    let mut dst=vec![0;graph.sources.len()+3];
    let n=crate::fe::cli_fe_graph(&data,&input,&pkg,&watch,&own,&failures,changed,&mut dst).unwrap();
    assert!(n>=3);
    if dst[1]!=u32::MAX {assert_eq!(input[3*dst[1] as usize],changed);}
    let paths=dst[3..n as usize].iter().map(|&p|{
        let mut r=crate::fe_packet::Reader(&data[p as usize..]);
        let len=r.word() as usize;
        std::str::from_utf8(&r.take(len)[dst[2] as usize..]).unwrap().to_owned()
    }).collect();
    (paths,dst[0]==0)
