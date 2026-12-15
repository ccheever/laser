        let mut ops=Vec::new();
        for instruction in exact_plan::bytecode::instructions(self.plan.code(code)){
            let i=instruction.ok()?;
            let op=match i.op{
                Op::LoadResource=>1, Op::Field=>2, Op::LoadDerive=>3,
                Op::Bool|Op::Number|Op::Str|Op::Eq|Op::Ne|Op::Not|Op::Jump|Op::JumpIfFalse|Op::Return=>0,
                _=>4,
            };
            ops.extend([op,i.args[0] as u32]);
        }
        let fields=self.fields.iter().map(|x|x.map_or(0,|i|i as u32+1)).collect::<Vec<_>>();
        let derives=self.derives[0].iter().map(|x|x.is_some() as u8).collect::<Vec<_>>();
        if !k::web_viewport_accept(&ops,&fields,&derives).unwrap(){return None}
