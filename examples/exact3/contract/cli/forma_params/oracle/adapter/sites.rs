    let mut packet=crate::fp::Packet::new(8);
    let a=packet.strings(&aliases.iter().cloned().collect::<Vec<_>>());
    let t=packet.string(token);
    packet.put(0,a);
    packet.put(1,t);
    let mut word=|s:&str|{
        let id=packet.string(s);
        packet.tuple(&[id,(token_role.is_some() && role(s)==token_role).into()])
    };
    let exprs:Vec<_>=synthetic.iter().map(|s|word(s)).collect();
    let strings:Vec<_>=plan.strings.iter().map(|s|word(s)).collect();
    let mut program=|name:&str, code:&[u8]|{
        let name=packet.string(name);
        let id=packet.bytes(plan.read_code(code).0);
        packet.tuple(&[name,id])
    };
    let slots=plan.slots.iter().map(|r|program(plan.str(r.name),plan.code(r.init))).collect();
    let actions=plan.actions.iter().map(|r|program("",plan.code(r.body))).collect();
    let derives=plan.derives.iter().map(|r|program(plan.str(r.name),plan.code(r.body))).collect();
    for (i,list) in [exprs,strings,slots,actions,derives].iter().enumerate(){
        let id=packet.list(list);
        packet.put(i+2,id);
    }
    let mut positions=Vec::new();
    let mut bindings=Vec::new();
