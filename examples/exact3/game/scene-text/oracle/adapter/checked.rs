    match verb {
        1=>response(1,ok,desc.digest,&crate::inspect::values(desc,&files),"",&refused),
        0=>response(0,ok,desc.digest,"","",&refused),
        2 if !ok=>no("refused","the texts do not check",&v.diagnostics),
        2=>match baked(desc,&v,&files) {
            Ok(fields)=>response(2,true,desc.digest,&fields,"",&refused),
            Err(why)=>no("bake",&why,&[]),
        },
        3=>response(3,ok,desc.digest,&describe(desc,&files).join(","),&crate::development::describe(desc),&refused),
