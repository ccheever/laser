    let id=StyleId::from_bit(u32::from(b.id));
    let mode=match id.map(disposition) {
        Some(Disposition::Print(Printer::Px))=>1,
        Some(Disposition::Print(Printer::Length))=>2,
        Some(Disposition::Print(Printer::Percent))=>3,
        Some(Disposition::Print(Printer::Number))=>4,
        _=>0
    };
    let mut facts=vec![scope.component_def.is_some() as u32,mode,crate::shapes_bridge::numeric(b.id) as u32,0];
    if crate::shapes_bridge::emit(25,&facts,&[])=="N"{return Ok(None)}
    facts[3]=1;
    for ins in exact_plan::bytecode::instructions(plan.code(b.expr)){
        let ins=ins.map_err(|e|format!("{e:?}"))?;
        facts.push(match ins.op {
            Opcode::LoadDerive=>plan.derives.get(ins.args[0] as usize)
                .map_or(0,|d|(plan.type_(d.ty).kind==TypeKind::Number) as u32),
            _=>0
        });
    }
    if crate::shapes_bridge::emit(25,&facts,&[])=="N"{return Ok(None)}
    let value=lower(plan,b.expr,scope)?;
    facts.remove(3);
    Ok(Some(crate::shapes_bridge::emit(20,&facts,&[css_name(id.unwrap()),&value])))
