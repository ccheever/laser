mod batches {
    use super::{Value, identical};
    use exact_core::keyed::instances::Context;
    use exact_core_regions::template::Enclosing;
    include!("batch_adapter.rs");

    pub fn compare(key:&Value,item:&Value,i:usize){
        let mut batch=Batch::new();
        let depth=if i<4096 {i%13}else{0};
        let inputs=(0..depth).map(|j|Enclosing{
            region:(j+i) as u32,value:match j%4 {0=>None,1=>Some(Value::Unit),2=>Some(key.clone()),_=>Some(item.clone())},
            index:match j%3 {0=>None,1=>Some(0),_=>Some(usize::MAX)},
            context:Context::default(),lazy:None,
        }).collect::<Vec<_>>();
        let head=batch.enclose(inputs.clone());
        let mut batch=batch.publish(key.clone(),item.clone(),i,usize::MAX,i%2==0,i%9);
        if i<4096{
            let got=batch.pin().frames(head);
            assert_eq!(got.len(),inputs.len());
            for (a,b) in got.iter().zip(inputs){
                assert_eq!((a.region,a.index),(b.region,b.index));
                assert_eq!(a.value.is_some(),b.value.is_some());
                if let Some(v)=b.value {assert!(identical(a.value.as_ref().unwrap(),&v));}
            }
        }
        let row=batch.row();
        assert_eq!(&row[2..],&[i as u64,u64::from(i%2==0),usize::MAX as u64,(i%9) as u64]);
        for (index,original) in [key,item].into_iter().enumerate(){
            let got=batch.value(row[index]);
            assert!(identical(&got,original),"sample {i}, field {index}, {got:?} / {original:?}");
        }
        if i<4096 {
            let loan=batch.pin();
            let old=alloc::rc::Rc::downgrade(&batch);
            batch=Batch::new().publish(Value::Unit,Value::NONE,0,0,false,0);
            assert_eq!(batch.row(),[1,2,0,0,0,0]);
            assert_eq!(loan.0.row(),row);
            assert_eq!(loan.frames(head).len(),depth);
            assert!(identical(&loan.0.value(row[1]),item));
            drop(loan);
            assert!(old.upgrade().is_none());
        }
    }
}
