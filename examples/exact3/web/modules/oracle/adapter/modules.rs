pub(crate) fn runtime(plan: &Plan, census: &crate::census::Census) -> String {
    let m = &plan.facts.modules;
    let (loaders, ends) = crate::kw::table(
        m.loaders
            .iter()
            .flat_map(|(ext, path)| [ext.as_str(), path.as_str()]),
    );
    let configs = serde_json::to_vec(&m.configs).unwrap();
    let views = serde_json::to_vec(&m.views).unwrap();
    crate::kw::text("modules_runtime", |dst| {
        crate::kw::k::web_modules_runtime(
            (!plan.routes.is_empty()).into(),
            census.embed.is_some().into(),
            census.fragment.is_some().into(),
            m.has_views().into(),
            &loaders,
            &ends,
            &configs,
            &views,
            m.grants.as_bytes(),
            dst,
        )
    })
}
