#[test]
fn cd_trace_family() {
    struct Inputs(Vec<Value>);
    impl Scope for Inputs {
        fn slot(&mut self,_:exact_plan::SlotsId,_:usize)->Result<Value,Trap>{Ok(Value::list(self.0.clone()))}
        fn executable(&self,_:u32)->Option<alloc::rc::Rc<[Step]>>{None}
        fn cut(&self,_:Option<u32>)->Option<u16>{None}
    }
    fn run(code:&[Step],_:&Plan,scope:&mut dyn Scope)->Result<Value,Trap>{
        if code.is_empty(){scope.slot(exact_plan::SlotsId(0),0)}else{scope.param(0,0)}
    }
    let p=exact_plan::builder::PlanBuilder::default();
    let row=Resource{name:"people".into(),source:"one".into(),ty:TypesId(0),context:0,placeholder:Value::NONE,baked:None,args:vec![],gate:None,mount:None,held:Default::default(),family:None,binding:0,fetch:None};
    let mut family=Family{dependent_join:false,list:vec![],key:exact_core_eval::lower(&[10,0,0,40]).unwrap(),initial:Value::NONE,live:Default::default()};
    for keys in [vec![5,4,5,3],vec![3,4,9],vec![3,6,2,6],vec![6],vec![]] {
        let mut items=Inputs(keys.iter().map(|&x|Value::Number(x as f64)).collect());
        let Some(Question::Family(update))=family.ask(&row,p.plan(),run,&mut items,false,None,None).unwrap() else {panic!()};
        let edit=update.get::<Edit>().unwrap();
        println!("CDV family {} {} {} {} {:?} {:?}",edit.live.by_id.len(),edit.issue.len(),edit.live.pending,edit.live.stale,keys,edit.live.order);
        family.live=edit.live.clone();
    }
}
