        let mut values=Vec::new();
        let mut flags=Vec::new();
        for ((command,limits),&early) in commands.iter().zip(&self.limits).zip(&self.early) {
            let unit=unit_for(units,command);
            let check=unit.map_or(command.command.as_str(),|u|u.check.as_str());
            let flag=super::lo_port::binding::ffi::lo_dispatch_preparation(unit.is_some(),early,
                unit.is_some_and(|u|u.build_prepare.is_some()),unit.is_some_and(|u|u.tool_build.is_some()),
                artifact_key(unit,check).is_some(),unit.is_some_and(|u|!u.requires.is_empty())).unwrap();
            flags.push(flag as u8);
            values.push(u64::try_from(limits.prepare.as_nanos()).unwrap());
            values.push(u64::try_from(limits.run.as_nanos()).unwrap());
        }
        let mut sums=[0;3];
        assert!(super::lo_port::binding::ffi::lo_dispatch_bound(&values,&flags,&mut sums).unwrap());
        super::lo_port::hit("bound");
        let phases=Duration::new(sums[0],sums[1].try_into().unwrap());
        let helpers=Duration::from_secs(sums[2]);
