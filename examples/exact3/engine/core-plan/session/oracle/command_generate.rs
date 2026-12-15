
fn differential_commands() {
    type Row=(String,u64,u64,Vec<u8>);
    fn put(dst:&mut Vec<u64>,bytes:&[u8]) {
        for part in bytes.chunks(8) {
            let mut word=[0;8];
            word[..part.len()].copy_from_slice(part);
            dst.push(u64::from_le_bytes(word));
        }
    }
    fn check(k:&mut host::Session, mode:u64, rows:&[Row]) {
        let mut expected=vec![0,rows.len() as u64];
        for (name,arity,id,wire) in rows {
            expected.push(((name.len() as u64)<<32)|arity);
            put(&mut expected,name.as_bytes());
            if mode!=2 {
                expected.extend([*id,wire.len() as u64]);
                put(&mut expected,wire);
            }
        }
        let count=expected.len();
        expected[0]=count as u64;
        let mut head=[mode,0];
        assert_eq!(k.send(0,121,&[],&[],&mut head).unwrap(),0);
        assert_eq!(head,expected[..2]);
        let mut data=vec![0;count];
        data[0]=mode;
        assert_eq!(k.send(0,121,&[],&[],&mut data).unwrap(),0);
        assert_eq!(data,expected);
    }
    let mut rng=Seed(0xda7a55c01504);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut dialogs:Vec<String>=Vec::new();
    let mut commands=Vec::new();
    let mut ticket=0;
    let mut seen=[0u64;6];
    for step in 0..1_000_000 {
        if commands.is_empty() || (commands.len()<14 && rng.next()%5<3) {
            let mut data=Vec::new();
            let mut sizes=Vec::new();
            let mut rows=Vec::new();
            let append=rng.next()%2;
            let mut issued=vec![0];
            for _ in 0..=rng.next()%3 {
                let name=match rng.next()%6 {
                    0=>String::from("retry"),
                    1=>String::new(),
                    2=>String::from("showModal"),
                    3=>String::from("close"),
                    _=>rng.text().as_str().unwrap().to_owned(),
                };
                let n=rng.next()%4;
                let args:Vec<_>=(0..n).map(|i|if i==0 && rng.next()%2==0 {
                    Value::str(["","one","two","🚪","aa\0bb"][rng.next() as usize%5])
                } else {rng.value(2)}).collect();
                let id=args.first().and_then(Value::as_str);
                if append==1 && let Some(id)=id {
                    if name=="showModal" || name=="close" {dialogs.retain(|d|d!=id);}
                    if name=="showModal" {dialogs.push(id.to_owned());}
                }
                let list=Value::list(args.clone());
                let mut wire=list.to_bytes();
                if rng.next()%40==0 {wire.clear();}
                data.extend(name.as_bytes());
                let size=if wire.is_empty() && id.is_some() {
                    let bytes=id.unwrap().as_bytes();
                    data.extend(bytes);
                    (bytes.len() as u64+1)<<32
                } else {
                    data.extend(&wire);
                    wire.len() as u64
                };
                sizes.extend([((name.len() as u64)<<32)|n,size]);
                let mut loan=0;
                if wire.is_empty() || Value::from_bytes(&wire).is_err() {
                    wire.clear();
                    ticket+=1;
                    loan=ticket;
                }
                issued.push(loan);
                rows.push((name,n,loan,wire));
            }
            issued[0]=ticket;
            let mut msg=vec![0;issued.len()];
            msg[0]=append;
            assert_eq!(k.send(0,120,&data,&sizes,&mut msg).unwrap(),0,"batch {step}");
            assert_eq!(msg,issued);
            seen[append as usize]+=rows.len() as u64;
            if append==0 { rows.append(&mut commands); commands=rows; }
            else { commands.extend(rows); }
        } else {
            let mode=rng.next()%3;
            let mut decisions=Vec::new();
            let mut order=vec![0;commands.len()+1];
            order[0]=mode;
            let mut picked=Vec::new();
            let mut retained=Vec::new();
            let mut accepted=Vec::new();
            let mut kept=Vec::new();
            if mode==2 {check(&mut k,2,&commands);}
            for (i,row) in commands.drain(..).enumerate() {
                let yes=if mode==0 {true} else if mode==1 {row.0=="retry"} else {
                    let yes=rng.next()%2!=0;
                    decisions.push(u64::from(yes));
                    yes
                };
                if yes {picked.push(row); accepted.push(i as u64);}
                else {retained.push(row); kept.push(i as u64);}
            }
            seen[2+mode as usize]+=picked.len() as u64;
            assert_eq!(k.send(0,48,b"retry",&decisions,&mut order).unwrap(),0);
            assert_eq!(order[0],picked.len() as u64);
            accepted.extend(kept);
            assert_eq!(order[1..],accepted);
            check(&mut k,1,&picked);
            assert_eq!(k.send(0,122,&[],&[],&mut [0;10]).unwrap(),0);
            commands=retained;
        }
        check(&mut k,0,&commands);
        // Keep the live set bounded while checking long and empty names.
        if dialogs.len()>12 {
            let id=dialogs.remove(0);
            let mut answer=[0;10];
            assert_eq!(k.send(0,7,id.as_bytes(),&[],&mut answer).unwrap(),0);
            assert_eq!(answer[0],1);
        }
        let mut head=[0;10];
        let index=rng.next()%(dialogs.len() as u64+1);
        head[0]=index;
        assert_eq!(k.send(0,8,&[],&[],&mut head).unwrap(),0);
        assert_eq!(head[0],dialogs.len() as u64);
        if let Some(id)=dialogs.get(index as usize) {
            let mut words=vec![(id.len() as u64)<<32];
            put(&mut words,id.as_bytes());
            assert_eq!(head[1],words.len() as u64);
            assert_eq!(&head[2..2+words.len()],&words);
        } else {assert_eq!(head[1],0);}
    }
    seen[5]=ticket;
    print!("1000000 ");
    for n in seen {print!("{n} ");}
}

// Execute the same lowered body in Exact3 and K. The second command
// consumes no stack values. Each call records its own byte offset.
fn differential_emits() {
    use exact_core_eval::{Scope,Step,Trap};
    use exact_plan::{SlotsId,StrId};
    struct Sink {
        args:Vec<Value>,
        calls:Vec<(StrId,Vec<Value>,usize)>,
    }
    impl Scope for Sink {
        fn executable(&self,_:u32)->Option<std::rc::Rc<[Step]>> {None}
        fn cut(&self,_:Option<u32>)->Option<u16> {None}
        fn slot(&mut self,_:SlotsId,pc:usize)->Result<Value,Trap> {Err(Trap::Malformed{pc})}
        fn param(&self,index:u16,_:usize)->Result<Value,Trap> {Ok(self.args[index as usize].clone())}
        fn command(&mut self,name:StrId,args:Vec<Value>,pc:usize)->Result<(),Trap> {
            self.calls.push((name,args,pc));
            Ok(())
        }
    }
    let plan=contract::compile("component App:\n  state a = 1\n  view:\n    text \"ok\"\n").unwrap();
    let mut rng=Seed(0xda7a55c01505);
    let count=plan.strings.len() as u64;
    assert!(count>=2);
    let mut bytes=0;
    let mut arguments=0;
    let mut calls=0;
    for n in 0..5u8 {
        let mut code=Vec::new();
        for index in 0..n {code.extend([9,index,0]);}
        code.extend([35,1,0,0,0,n,0,35,0,0,0,0,0,0,40]);
        let body=exact_core_eval::lower(&code).unwrap();
        for _ in 0..200_000 {
            let mut input=Vec::new();
            let mut keys=Vec::new();
            let mut sink=Sink{args:Vec::new(),calls:Vec::new()};
            for i in 0..n {
                let v=rng.value(2);
                input.extend(v.to_bytes());
                sink.args.push(v);
                keys.extend([0x900000000|u64::from(i),input.len() as u64]);
            }
            keys.extend([0x2300000001,count,0x2300000000,count]);
            exact_core_eval::run(&body,&plan,&mut sink).unwrap();
            let mut audit=[0;6];
            let mut output=[0;2310];
            let mut msg=[3,4,n as u64,n as u64,0,0,91,92];
            assert_eq!(ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut audit,&mut output).unwrap(),0);
            assert_eq!((msg[0],msg[6],msg[7]),(2,0,0));
            assert_eq!(sink.calls.len(),2);
            let mut offset=0;
            for (row,(name,args,pc)) in audit.chunks_exact(3).zip(sink.calls) {
                let arity=args.len();
                let wire=Value::list(args).to_bytes();
                let end=offset+wire.len();
                assert_eq!(row,[1<<63|u64::from(name.0)<<16|arity as u64,end as u64,3<<32|pc as u64]);
                assert_eq!(output[offset..end],wire);
                offset=end;
                calls+=1;
                arguments+=arity;
            }
            assert_eq!(msg[1],offset as u64);
            bytes+=offset;
        }
    }
    print!("1000000 {calls} {arguments} {bytes} ");
}
