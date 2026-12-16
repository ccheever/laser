fn record(builder:&Path,selected:&SelectedPlan,links:&str,archive:&Path)->Result<[String;3],String>{
    let plan=&selected.archive_plan;
    let mut args=Vec::new();
    let mut store=None;
    let mut inputs=Vec::new();
    let mut fields=std::array::from_fn(|_|String::new());
    let mut reply=Ok(());
    let mut step=0;
    loop {
        step=crate::adapter::k::mac_pack_build(step,plan.mac_store.is_some(),reply.is_ok()).unwrap();
        reply=match step {
            1=>core_archive_recipe("target",plan,Some("core-links.rs"))
                .map(|v|args=v).map_err(|e|format!("Mac host recipe: {e:?}")),
            2=>digest(plan.mac_store.as_deref().unwrap()).map(|v|store=Some(v)),
            3=>{
                inputs=crate::adapter::recipe_bytes(&args,plan.deployment_target.as_deref(),
                    links,store.as_deref(),&plan.mac_store_sources);
                Ok(())
            }
            4=>digest(builder).map(|v|fields[0]=v),
            5=>{fields[1]=crate::adapter::sha(&inputs);Ok(())}
            6=>digest(archive).map(|v|fields[2]=v),
            7=>return Ok(fields),
            8=>return Err(reply.unwrap_err()),
            _=>panic!("invalid archive recipe request"),
        };
    }
}
