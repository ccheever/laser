        let id = ResourcesId(i as u32);
        if !cli_k::cli_driver_visit(
            sources.get(i).is_some_and(|s| s.account_scoped()),
            !row.each.is_empty(),
            runner.plan().pagination(id).is_some(),
        ).unwrap() { continue; }
        let name = runner.plan().str(row.name).to_string();
        let value = runner.resource(&name);
        let action = cli_k::cli_bake_with_warnings(
            runner.resource_reads_store(&name),
            pending.contains(&name),
            runner.resource_is_placeholder(&name),
            runner.resource_draws_entropy(&name),
            dated.get(i) == Some(&true),
            value.is_some(),
        ).unwrap();
        if action & 1 != 0 { b.set_resource_reader(id, true); }
        if action & 2 != 0 {
            b.set_resource_initial(id, value.unwrap());
            b.set_resource_initial_args(id, runner.resource_args(&name).expect("settled resource"));
        }
