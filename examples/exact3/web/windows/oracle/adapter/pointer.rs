        let code=|c:Code|((c.offset as u64)<<32)|c.len as u64;
        let subjects:Vec<_>=pointer.guards.get(&marker).into_iter().flatten()
            .flat_map(|&(guard,before)|[code(before),code(plan.regions[guard].subject)]).collect();
        if crate::windows_k::web_grouped_pointer_checks(census.pointer.style(marker,StyleId::Display),
            pointer.always_shown.contains(&marker),census.pointer.marks(marker),&subjects).unwrap(){
