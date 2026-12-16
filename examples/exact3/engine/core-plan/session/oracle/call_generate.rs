// Run the provider's lowered instruction on the same loans as op 112.
// The last batch guarantees a match after a supplementary character.
fn differential_calls() {
    use exact_core_eval::{Scope,Step,Trap};
    use exact_plan::SlotsId;

    struct Inputs {
        args: Vec<Value>,
        store: Option<(SlotsId,Value,usize)>,
    }
    impl Scope for Inputs {
        fn executable(&self,_:u32)->Option<std::rc::Rc<[Step]>> {None}
        fn cut(&self,_:Option<u32>)->Option<u16> {None}
        fn slot(&mut self,_:SlotsId,pc:usize)->Result<Value,Trap> {Err(Trap::Malformed{pc})}
        fn param(&self,index:u16,_:usize)->Result<Value,Trap> {
            Ok(self.args[index as usize].clone())
        }
        fn store(&mut self,slot:SlotsId,v:Value,pc:usize)->Result<(),Trap> {
            assert!(self.store.replace((slot,v,pc)).is_none());
            Ok(())
        }
    }

    let plan=contract::compile("component App:\n  state a = 1\n  state b = 2\n  view:\n    text \"ok\"\n").unwrap();
    let mut rng=Seed(0xda7a55c01506);
    let mut lists=0;
    let mut zeros=0;
    let mut hits=0;
    let mut misses=0;
    let mut total=0;
    for (batch,id) in [2,3,5,22,34,35,40,46,47,40u8].into_iter().enumerate() {
        let binary=matches!(id,22|34|35|40);
        let mut code=vec![9,0,0];
        if binary {code.extend([9,1,0]);}
        code.extend([33,id,34,1,0,0,0,40]);
        let body=exact_core_eval::lower(&code).unwrap();
        for trial in 0..100_000 {
            let args=match id {
                2|3 if trial%2==0=>{
                    lists+=1;
                    let items=(0..rng.next()%6).map(|_|rng.value(2)).collect();
                    vec![Value::list(items)]
                }
                2|3=>vec![rng.text()],
                5|46|47=>{
                    let n=match trial%11 {
                        0=>-0.0,
                        1=>-0.5,
                        2=>(-0.5f64).next_up(),
                        3=>(-0.5f64).next_down(),
                        4=>0.5f64.next_down(),
                        5=>(rng.next() as i32) as f64+0.5,
                        _=>f64::from_bits(rng.next()),
                    };
                    vec![Value::Number(if n.is_finite() {n} else {f64::MAX})]
                }
                _ if batch==9=>{
                    let prefix=rng.text();
                    vec![Value::str(&format!("😀{}z",prefix.as_str().unwrap())),Value::str("z")]
                }
                _=>{
                    let a=rng.text();
                    let b=if trial%4==0 {a.clone()} else {rng.text()};
                    vec![a,b]
                }
            };
            let n=args.len() as u64;
            let mut keys=vec![1];
            let mut input=Vec::new();
            for (i,v) in args.iter().enumerate() {
                input.extend(v.to_bytes());
                keys.extend([0x900000000|i as u64,input.len() as u64]);
            }
            let mut scope=Inputs{args,store:None};
            exact_core_eval::run(&body,&plan,&mut scope).unwrap();
            let (slot,value,pc)=scope.store.unwrap();
            if let Value::Number(x)=&value {
                if x.to_bits()==(-0.0f64).to_bits() {zeros+=1;}
                if id==40 {
                    if *x<0.0 {misses+=1;} else {hits+=1;}
                    if batch==9 {assert!(*x>=2.0);}
                }
            }
            let mut msg=[7,8,n,n,2,1,77];
            let mut stores=[0;3];
            let mut output=[0;9];
            let status=ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap();
            assert_eq!(status,0,"call {id} trial {trial}");
            let expected=value.to_bytes();
            assert_eq!((msg[0],msg[1],msg[6]),(1,expected.len() as u64,0));
            assert_eq!(stores,[slot.0 as u64,msg[1],7<<32|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"call {id} trial {trial}");
            total+=1;
        }
    }
    // Compare the public evaluator's libm bits, signed-zero ties
    // and fresh list construction. Invalid ranges must fall back
    // without leaking a slot into the candidate.
    let mut math=Seed(0xda7a55c01508);
    let mut numbers=0;
    let mut ranges=0;
    let mut invalid_ranges=0;
    let mut formatted=0;
    let mut invalid_digits=0;
    for id in [6,7,52,53,57,4,49,50u8] {
        let binary=matches!(id,6|7|49|50);
        let mut code=vec![9,0,0];
        if binary {code.extend([9,1,0]);}
        code.extend([33,id,34,1,0,0,0,40]);
        let body=exact_core_eval::lower(&code).unwrap();
        for trial in 0..200_000 {
            let finite=|bits| {
                let v=f64::from_bits(bits);
                if v.is_finite() {v} else {f64::MAX}
            };
            let x=if id==57 {
                match trial%16 {
                    0=>-1.,
                    1=>1.5,
                    _=>(math.next()%32) as f64,
                }
            } else {
                match trial%8 {
                    0=>-0.,
                    1=>(math.next() as i32 as f64)*std::f64::consts::FRAC_PI_2,
                    2=>(math.next() as i32 as f64)/1e9,
                    _=>finite(math.next()),
                }
            };
            let mut args=vec![Value::Number(x)];
            if id==4 && trial%3==0 {
                args[0]=Value::Bool(trial%2==0);
            } else if id==49 || id==50 {
                let limit=if id==49 {100} else {20};
                let places=match trial%20 {
                    0=>-1.,
                    1=>limit as f64+1.,
                    2=>1.5,
                    3=>limit as f64,
                    _=>(math.next()%(limit+1)) as f64,
                };
                args.push(Value::Number(places));
            } else if binary {
                let y=match trial%8 {0=>0.,1=>x,_=>finite(math.next())};
                args.push(Value::Number(y));
            }
            let n=args.len() as u64;
            let mut keys=vec![1];
            let mut input=Vec::new();
            for (i,v) in args.iter().enumerate() {
                input.extend(v.to_bytes());
                keys.extend([0x900000000|i as u64,input.len() as u64]);
            }
            let mut scope=Inputs{args,store:None};
            let result=exact_core_eval::run(&body,&plan,&mut scope);
            let mut msg=[7,8,n,n,2,1,77];
            let mut stores=[0;3];
            let mut output=[0;400];
            let status=ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap();
            if let Err(Trap::TypeMismatch{..})=result {
                assert!(matches!(id,49|50) && trial%20<3);
                assert!(scope.store.is_none());
                assert_eq!((status,stores),(12,[0;3]));
                invalid_digits+=1;
                continue;
            }
            if let Err(Trap::RangeCount{..})=result {
                assert_eq!(id,57);
                assert!(scope.store.is_none());
                assert_eq!((status,stores),(12,[0;3]));
                invalid_ranges+=1;
                continue;
            }
            result.unwrap();
            let (slot,value,pc)=scope.store.unwrap();
            let expected=value.to_bytes();
            assert_eq!(status,0,"math call {id} trial {trial} {:?}",scope.args);
            assert_eq!((msg[0],msg[1],msg[6]),(1,expected.len() as u64,0));
            assert_eq!(stores,[slot.0 as u64,msg[1],7<<32|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"math call {id} trial {trial} {:?}",scope.args);
            match id {
                57=>ranges+=1,
                4|49|50=>formatted+=1,
                _=>numbers+=1,
            }
        }
    }
    print!("{numbers} {ranges} {invalid_ranges} {formatted} {invalid_digits} ");
    // Fresh results only. Compare outer failure and refusal to publish
    // for invalid path segments, and every canonical result byte otherwise.
    let mut random=Seed(0xda7a55c01507);
    let mut fresh=0;
    let mut refused=0;
    let mut encoded=0;
    for id in [20,21,23,36,37,38,41,45,56,62,22,28,40,54u8] {
        let n=match id {36|37=>3u8,41|22|28|40=>2,_=>1};
        let mut code=Vec::new();
        for arg in 0..n {code.extend([9,arg,0]);}
        code.extend([33,id,34,1,0,0,0,40]);
        let body=exact_core_eval::lower(&code).unwrap();
        for trial in 0..75_000 {
            let text=random.text();
            let args=match id {
                21 if trial%4==0=>vec![Value::str(["",".",".."][trial%3])],
                23=>vec![Value::str(&format!("\u{FEFF}{}\u{3000}",text.as_str().unwrap()))],
                36=>vec![text,Value::Number((random.next()%32) as f64-16.5),
                              Value::Number((random.next()%32) as f64-16.5)],
                37=>vec![text,random.text(),Value::str(["","$&","$'","$`","$$","&🪴"][trial%6])],
                38|56=>vec![Value::str(&format!("ΣΟΣİß{}Σ",text.as_str().unwrap()))],
                41=>vec![text,random.text()],
                45 if trial%2==0=>vec![Value::str(&format!(" {}.{}e-{} ",random.next(),random.next(),random.next()%370))],
                22|28|40|54=>{
                    let mut items=Vec::new();
                    for i in 0..random.next()%8 {
                        let value=match trial%4 {
                            0 if id!=54=>random.text(),
                            1 if id!=54=>Value::Bool(random.next()&1==1),
                            _=>Value::Number((random.next() as i32) as f64/((i+1) as f64)),
                        };
                        items.push(value);
                    }
                    let mut values=vec![Value::list(items.clone())];
                    if id==28 {values.push(text.clone());}
                    if id==22 || id==40 {
                        let key=if trial%3==0 || items.is_empty() {text}
                                else {items[random.next() as usize%items.len()].clone()};
                        values.push(key);
                    }
                    values
                }
                _=>vec![text],
            };
            let mut keys=vec![1];
            let mut input=Vec::new();
            for (i,v) in args.iter().enumerate() {
                input.extend(v.to_bytes());
                keys.extend([0x900000000|i as u64,input.len() as u64]);
            }
            let mut scope=Inputs{args,store:None};
            let result=exact_core_eval::run(&body,&plan,&mut scope);
            let mut msg=[7,8,n.into(),n.into(),2,1,77];
            let mut stores=[0;3];
            let mut output=[0;2310];
            let status=ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap();
            if let Err(Trap::PathParameter{..})=result {
                assert_eq!((id,status,stores),(21,12,[0;3]));
                assert!(scope.store.is_none());
                refused+=1;
                continue;
            }
            result.unwrap();
            let (slot,value,pc)=scope.store.unwrap();
            let expected=value.to_bytes();
            assert_eq!(status,0,"fresh call {id} trial {trial} {:?}",scope.args);
            assert_eq!((msg[0],msg[1],msg[6]),(1,expected.len() as u64,0));
            assert_eq!(stores,[slot.0 as u64,msg[1],7<<32|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"fresh call {id} trial {trial} {:?}",scope.args);
            fresh+=1;
            encoded+=expected.len();
        }
    }
    print!("{fresh} {refused} {encoded} ");
    print!("{total} {lists} {zeros} {hits} {misses} ");
}
