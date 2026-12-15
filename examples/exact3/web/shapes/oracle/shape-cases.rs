#[test]
fn shapes_extra_view_state(){
    for n in [0,1,9,10,127] {
        for present in [false,true]{
            let mut v=ViewFunctions::default();
            v.bodies.resize(n,String::new());
            let mut template=String::new();
            let value="['ä',12]\n";
            let name=v.constant(value,present.then_some(&mut template));
            let op=if template.is_empty(){'N'}else{'T'};
            crate::observe::record(2,&[n as u32,present as u32],&[value],&format!("{op}{name}\n{}",v.bodies[n]));
            v.declare_named(&name,"p,q","return p+q");
            crate::observe::record(3,&[],&[&name,"p,q","return p+q"],&v.bodies[n+1]);
            for _ in 0..2{
                let before=v.bodies.len();
                let answer=v.retained();
                let op=if before==v.bodies.len(){'H'}else{'D'};
                crate::observe::record(4,&[1+(op=='H') as u32],&[],&format!("{op}{answer}"));
            }
            for _ in 0..2{
                let batch=v.bodies.clone();
                let out=v.take();
                crate::observe::record(4,&[0],&batch.iter().map(String::as_str).collect::<Vec<_>>(),&out);
            }
        }
    }
    let shapes=Shapes::default();
    for i in [1,2,1,0,1,42,2,42,0] {
        let action=(i!=0).then_some(exact_plan::ActionsId(i));
        let body=String::from("same");
        let next=shapes.bodies.borrow().len();
        let old=shapes.bodies.borrow().get(&(action,body.clone())).copied();
        let answer=shapes.function(action,body);
        let event=if next==shapes.bodies.borrow().len(){'H'}else{'I'};
        crate::observe::record(5,&[next as u32,old.is_some() as u32,old.unwrap_or(0) as u32],&[],&format!("{event}{answer}"));
    }
}
