"""Keep evaluator values and the live Plan borrow on their original side."""
def install(path,edit):
    edit(path,'outside','    k::web_control_reference(for_plan(plan).decision.awaited.is_some() as u32).unwrap()')
    edit(path,'pure_s0','''
        active::walk(self.plan, vec![code]).iter().all(|ins| {
            let arg = *ins.args.first().unwrap_or(&0) as usize;
            let mut flags=self.known_slots.get(arg).copied().unwrap_or(false) as u8;
            if let Some(d)=self.plan.derives.get(arg) {
                flags |= 2 | ((d.owner.is_some() as u8)<<2) | ((d.unsettled as u8)<<3);
            }
            k::web_control_pure(ins.op as u8,arg as u8,flags,0).unwrap()
        })''')
    s=path.read_text()
    def replace(before,after):
        nonlocal s
        assert s.count(before)==1, before
        s=s.replace(before,after)
    replace('(text.op == Opcode::Str && end.op == Opcode::Return && code.next().is_none())',
            'k::web_control_literal(text.op as u8, end.op as u8, code.next().is_some() as u8).unwrap()')
    replace('plan.facts.route_arms.is_none() || !plan.resources.is_empty()',
            '!k::web_control_initial(plan.facts.route_arms.is_some() as u8,(!plan.resources.is_empty()) as u8,0,0,0).unwrap()')
    replace('plan.router == Some(SlotsId(i as u32)) || s.owner.is_some() || s.persist',
            '!k::web_control_initial(1,0,(plan.router==Some(SlotsId(i as u32))) as u8,s.owner.is_some() as u8,s.persist as u8).unwrap()')
    a=s.index('if ops.iter().any(|ins| {')
    b=s.index(' {\n                continue;',a)
    s=s[:a]+'''if !ops.iter().all(|ins|k::web_control_pure(ins.op as u8,0,0,1).unwrap())'''+s[b:]
    a=s.index('let unmatched = match (region.kind, val)')
    b=s.index('if unmatched {',a)
    s=s[:a]+'''let kind=match region.kind {RegionKind::When=>1,RegionKind::Match=>2,_=>0};
                            let tag=match val {Value::Bool(false)=>1,Value::Bool(true)=>2,
                                Value::Option(None)=>3,Value::Option(Some(_))=>4,_=>0};
                            let unmatched=k::web_control_unmatched(kind,tag,arm_idx.try_into().unwrap()).unwrap();
                            '''+s[b:]
    path.write_text(s)
