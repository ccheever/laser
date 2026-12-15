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
    print!("{total} {lists} {zeros} {hits} {misses} ");
}
