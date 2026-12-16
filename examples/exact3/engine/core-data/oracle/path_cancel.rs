// Issue two tickets, then visit the resources in both ticket orders.
// Exercise both the plain Book and the path through prepare_mutations.
fn cd_cancel_batch<const SENDS:bool>() {
    let b=exact_plan::builder::PlanBuilder::default();
    for descending in [false,true] {
        let mut data:Data<SENDS,true,false,false>=Data{next:1,..Default::default()};
        let mut questions=BTreeMap::new();
        for i in 0..2 {
            data.resources.push(Resource {
                name:"feed".into(),source:"read".into(),ty:TypesId(0),context:0,
                placeholder:Value::NONE,baked:None,args:vec![],gate:None,mount:None,
                held:Default::default(),family:None,binding:0,fetch:None,
            });
            questions.insert(i,Question::Ask{args:vec![],work:Work::Call(Call{
                target:"feed".into(),source:"read".into(),args:vec![],
            })});
        }
        let mut core=exact_core::CoreSession::new(7);
        let first=core.turn(|t|data.prepare(b.plan(),t,questions,Default::default(),&|_|unreachable!())).unwrap();
        data.install(first,0.);
        if descending { data.resources.swap(0,1); }
        let closing=[(0,Question::Close),(1,Question::Close)].into();
        let batch=core.turn(|t|data.prepare(b.plan(),t,closing,Default::default(),&|_|unreachable!())).unwrap();
        assert_eq!(batch.cancelled,[1,2]);
        data.install(batch,1.);
        assert_eq!(data.take_cancelled(),[1,2]);
    }
}

#[test]
fn cd_path_cancel_plain(){cd_cancel_batch::<false>();}
#[test]
fn cd_path_cancel_sends(){cd_cancel_batch::<true>();}
