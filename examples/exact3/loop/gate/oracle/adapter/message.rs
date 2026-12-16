        let first=confirmation.map(|index| &verdict.budget_misses[index]);
        let old_cpu=first.map_or(0,|m|m.observed_ms);
        let old_files=first.map_or(0,|m|m.deps_files);
        let message=|note|lo_string(|buf|lo_abi::lo_gate_message(
            decision,confirmation.is_some(),note,unit_ms,unit_wall_ms,files as u64,
            old_cpu,old_files as u64,options.build_budget.as_secs(),
            options.build_budget.subsec_millis(),(verdict.cost.build_seconds*1000.0).round() as u64,
            build_stop.unwrap_or_default().as_bytes(),unit.id.as_bytes(),output.log.as_bytes(),buf
        ).unwrap()).unwrap();
        let failure=(class!=0).then(||message(false));
        let mut defer = None;
        if let Some(index) = confirmation {
            let reason=message(true);
            verdict.budget_misses[index].confirmation =
                Some(ProcessorConfirmation { observed_ms: unit_ms, deps_files: files, reason });
