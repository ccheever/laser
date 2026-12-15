{
    use exact_plan::bytecode::Instruction;
    let mut random=41u32;
    for n in 0..96 {
        let mut ops=Vec::new();
        let mut words=Vec::new();
        for pc in 0..n%14 {
            random=random.wrapping_mul(1664525).wrapping_add(1013904223);
            let op=[Opcode::BindLocal,Opcode::DropLocal,Opcode::LoadLocal,Opcode::Map,Opcode::Filter,Opcode::LoadLocal,Opcode::LoadIndex][(random>>16) as usize % 7];
            let arg=if matches!(op,Opcode::Map|Opcode::Filter) {pc+random%4} else {random%2};
            ops.push(Instruction{pc:pc as usize,op,args:[arg as u64,0,0],number:0.});
            words.extend([pc,op as u32,arg]);
        }
        writeln!(rows,"reuse {} {} {}",n%2,analysis::reused(&ops,(n%2) as usize) as u8,
                 words.iter().map(u32::to_string).collect::<Vec<_>>().join(",")).unwrap();
    }
    for (w,same) in [(0,false),(1,false),(2,false),(6,false),(7,false),(18,false),(7,true)] {
        let mut result=known(Value::str("")).unwrap();
        for i in 0..w {
            let pair=alternatives::choice(Entry::default(),(Condition{js:format!("flag{}",if same {0} else {i}),key:None,taken:None},
                known(Value::str("y")).unwrap(),known(Value::str("n")).unwrap()),true);
            result=alternatives::concat(&result,&pair);
        }
        fn leaves(e:&Entry, dst:&mut Vec<String>) {
            if let Some((_,a,b))=e.choice.as_deref(){leaves(a,dst);leaves(b,dst);}
            else if let Some(s)=e.value.as_ref().and_then(Value::as_str){dst.push(s.into());}
        }
        let mut texts=Vec::new();
        leaves(&result,&mut texts);
        writeln!(rows,"lift {w} {} {} {}",same as u8,texts.len(),texts.join(",")).unwrap();
    }
}
