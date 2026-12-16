use exact_plan::Stdlib;

pub(super) fn observe() {
    assert_eq!(Stdlib::ALL.len(), 63);
    for &entry in Stdlib::ALL {
        let name = entry.name();
        #[cfg(ct_candidate)]
        {
            let f = crate::plan_provider::find(name).unwrap();
            let signature = crate::plan_provider::signature(f);
            println!(
                "signature {} {} {:?} {:?}",
                f.name(),
                signature.minimum,
                signature.params,
                signature.result
            );
        }
        #[cfg(not(ct_candidate))]
        println!(
            "signature {} {} {:?} {:?}",
            name,
            entry.min_arity(),
            entry.params(),
            entry.returns()
        );
    }
    #[cfg(ct_candidate)]
    assert!(crate::plan_provider::find("missing").is_none());
    for path in ["/notes/:id", "/notes/:id/:section", "/read/:slug"] {
        let program=format!("routes nav:\n  list \"/\":\n    note \"{path}\"\n  notfound\ncomponent App\n  view\n    text \"ok\"\n");
        let file = contract_syntax::parse(&program).unwrap();
        let shapes = crate::check_declarations(&file, None).unwrap();
        let t = shapes.routes.as_ref().unwrap();
        let names = t.param_names();
        assert!(!names.is_empty());
        println!("route fields {:?} {:?}", names, shapes.map.get("Params"));
        #[cfg(ct_candidate)]
        {
            use ct_ffi::ffi as k;
            let h = shapes.ct_route_input.as_ref().unwrap();
            for (i, row) in file.routes.as_ref().unwrap().rows.iter().enumerate() {
                assert_eq!(
                    k::ct_route_input_id(h, row.name.as_bytes(), 0),
                    Ok(i as u32)
                );
            }
            assert_eq!(k::ct_route_input_id(h, b"missing", 0), Ok(u32::MAX));
            for (i, name) in names.iter().enumerate() {
                assert_eq!(k::ct_route_input_id(h, name.as_bytes(), 1), Ok(i as u32));
                assert_eq!(k::ct_route_input_param(h, 1, i as u32), Ok(i as u32));
            }
            assert_eq!(
                k::ct_route_input_param(h, 1, names.len() as u32),
                Ok(u32::MAX)
            );
        }
    }
}
