#[test]
fn cd_path_members() {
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
    let mut expected=[vec![0,1,0,2],vec![2,1,3],vec![2,0,4,0],vec![0],vec![]].into_iter();
    for keys in [vec![5,4,5,3],vec![3,4,9],vec![3,6,2,6],vec![6],vec![]] {
        let mut items=Inputs(keys.iter().map(|&x|Value::Number(x as f64)).collect());
        let Some(Question::Family(update))=family.ask(&row,p.plan(),run,&mut items,false,None,None).unwrap() else {panic!()};
        let edit=update.get::<Edit>().unwrap();
        assert_eq!(edit.live.order,expected.next().unwrap());
        family.live=edit.live.clone();
        if keys.len()==4 && keys[0]==5 {
            let mut edit=update.payload.downcast::<Edit>().unwrap();
            edit.issue.reverse();
            let mut data:Data<true,true,true,true>=Data{next:1,..Default::default()};
            let mut core=exact_core::CoreSession::new(7);
            let changes=Question::Family(ListChange{payload:edit,..update});
            let draft=core.turn(|t|data.prepare(p.plan(),t,[(0,changes)].into(),Default::default(),&|_|unreachable!())).unwrap();
            assert_eq!(draft.sends.into_iter().map(|x|x.1).collect::<Vec<_>>(),
                [0,1,2].map(|id|Target::Member{family:0,id}));
        }
    }
}
