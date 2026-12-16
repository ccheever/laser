        let mut gaps = admission_counts::Census::default();
        let lookup = self.lookup::<{ u32::MAX }>();
        code::Scan::default().walk(p.code(code), |i| {
            let name = alloc::format!("{:?}", i.op);
            let opcode = (self.opcodes)(&name);
            let call = i.function.map(|f| alloc::format!("stdlib.{}", f.name()));
            let supported = call.as_ref().is_some_and(|key|lookup(key).is_some());
            let flags = adm::cp_links_check_code(opcode,call.is_some(),supported).unwrap();
            if flags & 1 != 0 { gaps.add(alloc::format!("opcode.{name}"),1); }
            if flags & 2 != 0 { gaps.add(call.unwrap(),1); }
        });
        Admission {used:Counts::new(),missing:gaps.finish()}.require_supported()
