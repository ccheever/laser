fn differential_values() {
    use exact_core_eval::{Scope,Step,Trap};
    use exact_plan::SlotsId;

    struct Snapshot { param:Value, root:Value, stored:Option<(SlotsId,Value,usize)> }
    impl Scope for Snapshot {
        fn executable(&self,_:u32)->Option<std::rc::Rc<[Step]>> {None}
        fn cut(&self,_:Option<u32>)->Option<u16> {None}
        fn slot(&mut self,slot:SlotsId,_:usize)->Result<Value,Trap> {
            assert_eq!(slot.0,0);
            Ok(self.root.clone())
        }
        fn param(&self,index:u16,_:usize)->Result<Value,Trap> {
            assert_eq!(index,0);
            Ok(self.param.clone())
        }
        fn store(&mut self,slot:SlotsId,v:Value,pc:usize)->Result<(),Trap> {
            assert!(self.stored.replace((slot,v,pc)).is_none());
            Ok(())
        }
    }

    let plan=contract::compile("component App:\n  state a = 1\n  state b = 2\n  view:\n    text \"ok\"\n").unwrap();
    let mut rng=Seed(0xda7a55c014ff);
    // Each body loads param 0 and possibly root 0. Exercise construction
    // and projection, text comparison and concatenation and nested tags.
    let tails:&[&[u8]]=&[&[],&[5],&[6,0,0,0,0,14,2,0,0,0],&[6,0,0,0,0,28],
        &[6,0,0,0,0,24],&[12,1,0],&[32],&[6,0,0,0,0,21]];
    let mut total=0;
    let mut bytes=0;
    let mut pair=0;
    for (kind,tail) in tails.iter().enumerate() {
        let code=[&[9,0,0][..], *tail, &[34,1,0,0,0,40]].concat();
        let body=exact_core_eval::lower(&code).unwrap();
        for trial in 0..125_000 {
            let param=match kind {
                3|4=>rng.text(),
                5=>Value::record(vec![Value::Unit,rng.value(3)]),
                6=>Value::some(rng.value(3)),
                _=>rng.value(3),
            };
            let root=match kind {
                3|4=>rng.text(),
                7=>param.clone(),
                _=>rng.value(2),
            };
            let mut input=param.to_bytes();
            let mut keys=vec![1,0x900000000,input.len() as u64];
            if tail.first()==Some(&6) {
                input.extend(root.to_bytes());
                keys.extend([0x600000000,input.len() as u64]);
                pair+=1;
            }
            let mut scope=Snapshot {param,root,stored:None};
            exact_core_eval::run(&body,&plan,&mut scope).unwrap();
            let (slot,value,pc)=scope.stored.unwrap();
            let mut stores=[0;3];
            let mut output=[0;2310];
            let mut msg=[7,8,1,1,2,1,77];
            let status=ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap();
            assert_eq!(status,0,"values mode {kind} trial {trial}");
            assert_eq!(msg[6],u64::from(kind==0),"origin mode {kind} trial {trial}");
            let expected=value.to_bytes();
            assert_eq!(&msg[..2],&[1,expected.len() as u64]);
            assert_eq!(stores,[slot.0 as u64,msg[1],(7u64<<32)|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"values mode {kind} trial {trial}");
            bytes+=expected.len();
            total+=1;
        }
    }
    let records=contract::compile(r#"type Label = { name: string }
type Entry = { label: Label, seen: bool }
component App:
  state model = Entry(label=Label(name="first"), seen=false)
  state copy = Label(name="initial")
  view:
    text model.label.name
"#).unwrap();
    let mut rng=Seed(0xda7a55c01502);
    let mut constructed=0;
    let mut wire=0;
    let mut count=0;
    for nested in [false,true] {
        let mut code=vec![9,0,0,13];
        let label=records.slots[1].ty.0;
        let entry=records.slots[0].ty.0;
        code.extend(label.to_le_bytes());
        if nested {
            code.extend([6,0,0,0,0,13]);
            code.extend(entry.to_le_bytes());
        }
        code.extend([34,1,0,0,0,40]);
        let body=exact_core_eval::lower(&code).unwrap();
        let kind=|id:u32| (13u64<<32)|u64::from(id);
        for trial in 0..500_000 {
            let param=rng.value(3);
            let root=rng.value(2);
            let mut input=param.to_bytes();
            let mut keys=vec![1,0x900000000,input.len() as u64,kind(label),1];
            if nested {
                input.extend(root.to_bytes());
                keys.extend([0x600000000,input.len() as u64,kind(entry),2]);
            }
            let mut scope=Snapshot {param,root,stored:None};
            exact_core_eval::run(&body,&records,&mut scope).unwrap();
            let (slot,value,pc)=scope.stored.unwrap();
            let mut stores=[0;3];
            let mut output=[0;2310];
            let mut msg=[7,8,1,1,2,1,77];
            assert_eq!(ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap(),0,
                       "record nested {nested} trial {trial}");
            let expected=value.to_bytes();
            assert_eq!(&msg[..2],&[1,expected.len() as u64]);
            assert_eq!(stores,[slot.0 as u64,msg[1],(7u64<<32)|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"record nested {nested} trial {trial}");
            assert_eq!(msg[6],0);
            wire+=expected.len();
            constructed+=1+usize::from(nested);
            count+=1;
        }
    }
    print!("{count} {constructed} {wire} ");
    print!("{total} {pair} {bytes} ");
}

fn differential_active() {
    // Match the Cell<Option<u32>> and reverse lookup in the source.
    let mut rng=Seed(0xda7a55c01500);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut current=None;
    let mut positions=Vec::new();
    let mut seen=[0u32;5];
    for step in 0..1_000_000 {
        let slot=rng.next()%16;
        let pc=rng.next()&0xffffffff;
        let op=match rng.next()%12 {
            0|1 if current.is_none()=>113,
            1|2 if current.is_some()=>115,
            3=>41,
            4..=7=>40,
            _=>114,
        };
        let mut msg=[0;10];
        msg[0]=slot;
        msg[1]=pc;
        if op==113 { msg[0]=match step%7 {0=>0,1=>0xffffffff,_=>rng.next()&0xffffffff}; }
        let action=msg[0];
        let status=k.send(0,op,&[],&[],&mut msg).unwrap();
        assert_eq!(status,0,"step {step} op {op}");
        match op {
            113=>{ current=Some(action); positions.clear(); seen[0]+=1; }
            115=>{ current=None; seen[1]+=1; }
            41=>positions.clear(),
            40=>{
                let expected=positions.iter().rev().find(|(id,_)| *id==slot).map(|p|p.1);
                assert_eq!((msg[0]!=0).then_some(msg[1]),expected,"site at {step}");
                seen[2]+=1;
            }
            114=>{
                if let Some(id)=current {
                    let site=(id<<32)|pc;
                    positions.push((slot,site));
                    assert_eq!(&msg[..2],&[1,site]);
                    seen[3]+=1;
                } else {
                    assert_eq!(msg[0],0);
                    seen[4]+=1;
                }
            }
            _=>unreachable!(),
        }
    }
    print!("1000000 ");
    for n in seen { print!("{n} "); }
}

fn differential_prefix() {
    // Match set_slots_direct plus the input to data.mutations and
    // settlement. Interleave write sites to scramble sparse arena order.
    let mut rng=Seed(0xda7a55c01501);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut pending=Vec::<(u64,u64,u64)>::new();
    let mut seen=[0u32;5];
    for step in 0..1_000_000 {
        let id=match rng.next()%32 { 31=>u32::MAX as u64, i=>i };
        let kind=rng.next()%5;
        let bits=match kind { 1=>rng.next(), 2=>rng.next()&1, _=>0 };
        let mut msg=[0;65];
        msg[..3].copy_from_slice(&[id,bits,kind]);
        let op=match rng.next()%24 {
            0=>32,
            1=>41,
            2..=6=>{ msg[1]&=0xffffffff; 39 },
            7..=13=>117,
            _=>116,
        };
        let size=if op==117 {1+2*pending.len()} else {10};
        assert_eq!(k.send(0,op,&[],&[],&mut msg[..size]).unwrap(),0,"step {step}");
        match op {
            32=>{pending.clear(); seen[0]+=1;}
            116=>{
                let at=if let Some(i)=pending.iter().position(|row|row.0==id) {
                    pending[i]=(id,bits,kind);
                    seen[1]+=1;
                    i
                } else {
                    pending.push((id,bits,kind));
                    seen[2]+=1;
                    pending.len()-1
                };
                assert_eq!(msg[0],at as u64);
            }
            117=>{
                assert_eq!(msg[0],pending.len() as u64);
                for (i,&(slot,raw,tag)) in pending.iter().enumerate() {
                    assert_eq!(&msg[1+i*2..3+i*2],&[(tag<<32)|slot,raw],"step {step}");
                    seen[4]+=1;
                }
                seen[3]+=1;
            }
            _=>(),
        }
        let mut read=[0;10];
        read[0]=id;
        assert_eq!(k.send(0,31,&[],&[],&mut read).unwrap(),0);
        if let Some((pos,(_,bits,kind)))=pending.iter().enumerate().find(|(_,row)|row.0==id) {
            assert_eq!(read[..4],[1,*bits,pos as u64,*kind],"lookup {step}");
        } else {assert_eq!(read[0],0);}
    }
    print!("1000000 ");
    for n in seen { print!("{n} "); }
}

fn differential_pool() {
    // Read after every write, including a failed canonical import.
    // The failed import must not replace the previous handle.
    let mut rng=Seed(0xda7a55c01503);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut view=Vec::<(u64,Vec<u8>)>::new();
    let mut seen=[0u64;6];
    for step in 0..1_000_000 {
        let id=rng.next()%16;
        let mut msg=[0u64;10];
        msg[0]=id;
        let choice=rng.next()%24;
        if choice==0 {
            assert_eq!(k.send(0,32,&[],&[],&mut msg).unwrap(),0);
            view.clear();
            seen[0]+=1;
        } else {
            let item=match choice {
                1=>Value::Unit,
                2..=4=>rng.text(),
                5=>Value::str(&"long text ⏰".repeat(12)),
                6..=11=>Value::some(rng.value(3)),
                12..=17=>Value::list(vec![rng.value(3),rng.value(2)]),
                _=>Value::record(vec![rng.value(2),rng.text(),rng.value(2)]),
            };
            let mut raw=item.to_bytes();
            let op=if choice==1 { raw.clear(); msg[2]=3; 116 } else { 118 };
            let status=k.send(0,op,&raw,&[],&mut msg).unwrap();
            if op==118 && Value::from_bytes(&raw).is_err() {
                assert_eq!(status,12,"pool refusal {step}");
                seen[1]+=1;
            } else {
                assert_eq!(status,0,"pool step {step}");
                let pos=if let Some(i)=view.iter().position(|row|row.0==id) {
                    seen[2]+=1;
                    view[i].1=raw;
                    i
                } else {
                    seen[3]+=1;
                    view.push((id,raw));
                    view.len()-1
                };
                assert_eq!(msg[0],pos as u64);
            }
        }
        let bytes=view.iter().find(|row|row.0==id).map_or(&[][..],|row|row.1.as_slice());
        let mut read=[0;10];
        read[0]=id;
        assert_eq!(k.send(0,31,&[],&[],&mut read).unwrap(),0);
        if let Some(pos)=view.iter().position(|row|row.0==id) {
            let kind=if bytes.is_empty(){3}else{5};
            assert_eq!(read[..4],[1,0,pos as u64,kind],"lookup {step}");
        } else {assert_eq!(read[0],0);}
        msg.fill(u64::MAX);
        msg[0]=id;
        assert_eq!(k.send(0,119,&[],&[],&mut msg).unwrap(),0);
        assert_eq!(msg[0],bytes.len() as u64,"pool read {step}");
        let mut larger=Vec::new();
        let data=if bytes.len()>72 {
            assert_eq!(msg[1],u64::MAX);
            seen[4]+=1;
            larger.resize(1+bytes.len().div_ceil(8),0);
            larger[0]=id;
            assert_eq!(k.send(0,119,&[],&[],&mut larger).unwrap(),0);
            assert_eq!(larger[0],bytes.len() as u64);
            &larger[1..]
        } else { &msg[1..] };
        for (i,word) in bytes.chunks(8).enumerate() {
            let mut padded=[0;8];
            padded[..word.len()].copy_from_slice(word);
            assert_eq!(data[i],u64::from_le_bytes(padded),"pool {step} word {i}");
        }
        seen[5]+=bytes.len() as u64;
    }
    print!("1000000 ");
    for n in seen { print!("{n} "); }
}
