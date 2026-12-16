mod receipts;
mod pack_values;
fn value_actions() {
    receipts::cases();
    pack_values::cases();
    pack_values::repeated_reads();
    pack_values::oversized_command();
    pack_values::wide_actions();
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {eprintln!("K value start");}
    let mut serial=0;
    let mut run=|plan:&Plan, action:u32, params:&[Value]| {
        let trace=&format!("value_action_{serial}");
        serial+=1;
        let mut session=launch(trace,plan,0.,true).unwrap();
        if let Some(rev)=session.take_revision() {session.acknowledge(rev.epoch).unwrap();}
        let row=&plan.actions[action as usize];
        let code=plan.code(row.body);
        let mut bytes=code.to_vec();
        let mut args=row.writes.iter().map(|w|u64::from(plan.write(w).slot.0)).collect::<Vec<_>>();
        let mut control=[u64::from(action),plan.actions.len() as u64,u64::from(row.params.len),params.len() as u64,
                         plan.slots.len() as u64,args.len() as u64,code.len() as u64,0];
        let mut reader=exact_plan::bytes::Reader::new(code);
        let mut writes=Vec::new();
        // These programs have straight-line bodies. Reconstruct the
        // sequence of read requests from the original instruction reader.
        while !reader.is_empty() {
            let pc=reader.position() as u64;
            let (op,operands)=exact_core_eval::instruction(&mut reader).unwrap();
            let arg=operands[0] as u32;
            if op as u8==35 {
                let key=(35u64<<32)|u64::from(arg);
                record_bytes(trace,112,&bytes,&args,&control,15,&[key,pc]);
                args.extend([key,plan.strings.len() as u64]);
                writes.push(((1<<63)|(u64::from(arg)<<16)|operands[1],pc));
                continue;
            }
            if op as u8==13 {
                let key=(13u64<<32)|u64::from(arg);
                record_bytes(trace,112,&bytes,&args,&control,15,&[key,pc]);
                args.extend([key,u64::from(plan.types[arg as usize].fields.len)]);
                continue;
            }
            let literal;
            let value=match op as u8 {
                2=>{literal=Value::str(plan.str(exact_plan::StrId(arg))); &literal}
                6=>session.slot(SlotsId(arg)).unwrap(),
                9=>&params[arg as usize],
                34=>{writes.push((u64::from(arg),pc));continue}
                _=>continue,
            };
            let key=((op as u64)<<32)|u64::from(arg);
            record_bytes(trace,112,&bytes,&args,&control,15,&[key,pc]);
            bytes.extend(value.to_bytes());
            control[7]=(bytes.len()-code.len()) as u64;
            args.extend([key,control[7]]);
        }
        session.action(ActionsId(action),params).unwrap();
        assert!(!writes.is_empty());
        let mut result=vec![writes.len() as u64,0];
        let begin=bytes.len();
        let mut commands=session.commands().iter();
        for (dest,pc) in writes {
            let site=(u64::from(action)<<32)|pc;
            if dest>>63!=0 {
                let (name,values)=commands.next().unwrap();
                assert_eq!(name,plan.str(exact_plan::StrId((dest>>16) as u32)));
                assert_eq!(values.len(),dest as u16 as usize);
                bytes.extend(Value::list(values.clone()).to_bytes());
            } else {
                let slot=SlotsId(dest as u32);
                bytes.extend(session.slot(slot).unwrap().to_bytes());
                assert_eq!(session.last_write_pc(slot).unwrap(),site);
            }
            result[1]=(bytes.len()-begin) as u64;
            result.extend([dest,result[1],site]);
        }
        assert!(commands.next().is_none());
        record_bytes(trace,112,&bytes,&args,&control,0,&result);
    };

    include!("publication_case.rs");
    let source=r#"component App:
  state title = "original"
  state subtitle = "other"
  state equal = false
  action change(text: string):
    subtitle = title
    title = text
  action literal:
    title = "téléphone"
    equal = subtitle == "other"
  action compare(text: string):
    equal = title < text
  view:
    text title
"#;
    let p=contract::compile(source).unwrap();
    for text in ["","original","a","zero\0byte","éclair","😀","你好","a longer string with a heap allocation"] {
        run(&p,0,&[Value::str(text)]);
        run(&p,2,&[Value::str(text)]);
    }
    run(&p,1,&[]);
    let nested=contract::compile(r#"type Label = {
  name: string,
}
type Entry = {
  label: Label,
  seen: bool,
}
component App:
  state model = Entry(label=Label(name="first"), seen=false)
  state copy = Label(name="initial")
  action replace(input: string):
    copy = Label(name=model.label.name)
    model = Entry(label=Label(name=input), seen=true)
  view:
    text model.label.name
"#).unwrap();
    for text in ["","second","café","zero\0byte","before 😀 after"] {
        run(&nested,0,&[Value::str(text)]);
    }
    let effects=contract::compile(r#"component App:
  state title = "initial"
  action dismiss:
    close()
  action replace(input: string):
    title = input
    showModal(input)
  action both:
    showModal("confirm")
    close("confirm")
  view:
    text title
"#).unwrap();
    run(&effects,0,&[]);
    for text in ["confirm","字","zero\0byte"] {run(&effects,1,&[Value::str(text)]);}
    run(&effects,2,&[]);
    let calls=contract::compile(r#"component App:
  state size = 0
  state position = 0
  state yes = false
  state another = false
  action measure(input: string, key: string):
    size = input.length
    position = input.indexOf(key)
  action edges(input: string, key: string):
    yes = input.startsWith(key)
    another = input.endsWith(key)
  action search(input: string, key: string):
    yes = input.includes(key)
    another = input.isEmpty()
  action bounds(input: number):
    size = floor(input)
    position = ceil(input)
  action nearest(input: number):
    size = round(input)
  view:
    text "ok"
"#).unwrap();
    for (input,key) in [("",""),("","abc"),("😀abc","a"),("字é","é"),("zero\0byte","zero"),("aaaa","aa")] {
        for id in 0..3 {run(&calls,id,&[Value::str(input),Value::str(key)]);}
    }
    for input in [-1.5,-0.5,-0.,0.5,2.25] {
        for id in 3..5 {run(&calls,id,&[Value::Number(input)]);}
    }
    include!("leaf.rs");
    if std::env::var_os("CP_TRACE_NUMBERS").is_some() {eprintln!("K value finish");}
}
