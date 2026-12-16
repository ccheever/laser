mod batches {
    use super::{Value, identical};
    include!("batch_adapter.rs");

    pub fn compare(key:&Value,item:&Value,i:usize){
        let batch=Batch::new().publish(key.clone(),item.clone(),i,usize::MAX,i%2==0,i%9);
        let row=batch.row();
        assert_eq!(&row[2..],&[i as u64,u64::from(i%2==0),usize::MAX as u64,(i%9) as u64]);
        for (index,original) in [key,item].into_iter().enumerate(){
            let got=batch.value(row[index]);
            assert!(identical(&got,original),"sample {i}, field {index}, {got:?} / {original:?}");
        }
    }
}
