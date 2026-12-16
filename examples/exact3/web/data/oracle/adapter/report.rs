    let range=crate::provenance::declared(map,at,app).ok().flatten();
    let position=range.map(|r|serde_json::to_vec(&r).unwrap()).unwrap_or_default();
    Box::new(super::data_diagnostic(|nodes,pool,a,b,fix,dst|
        k::web_data_report(error.id.as_bytes(),source.as_bytes(),error.detail.as_bytes(),&position,
                           nodes,pool,a,b,fix,dst).unwrap()))
}
