    let range=crate::provenance::declared(map,at,app).ok().flatten();
    Box::new(super::data_diagnostic(0,&error.id,source,&error.detail,range))
}
