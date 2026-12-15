// Appended inside a scratch copy to observe private slot numbers.
pub fn trace() {
    use crate::members::Item;
    use std::io::Write;
    let mut out=std::io::BufWriter::new(std::io::stdout());
    let mut emit=|x:u32|out.write_all(&x.to_le_bytes()).unwrap();
    let mut table=Cells::default();
    let mut steps=Vec::new();
    for i in 0..40 {steps.push((true,i));}
    for i in (0..40).step_by(2){steps.push((false,i));}
    for i in 40..60 {steps.push((true,i));}
    for (add,i) in steps {
        let key=[(i*7)%60-30,0,0];
        let mask=1u32<<(i%31);
        if add {
            let (m,new)=table.get_mut(key,||Members::new(false));
            assert!(new);
            m.add(Item{min:[0.;3],max:[0.;3],index:u32::try_from(i).unwrap(),sides:0},mask);
            table.touch(&key);
        } else {
            table.find_mut(&key).unwrap().take(0,mask,|_,_|unreachable!());
            table.remove(&key);
        }
        let lo=*table.iter().map(|r|&r.0).min().unwrap();
        let hi=*table.iter().map(|r|&r.0).max().unwrap();
        let written=table.settle(Some((lo,hi)),|_|false);
        for v in [add as u32,key[0] as u32,mask,u32::try_from(table.slots.len()).unwrap(),
            table.place(&key).map_or(u32::MAX,|v|u32::try_from(v).unwrap()),lo[0] as u32,hi[0] as u32,u32::try_from(written).unwrap(),
            u32::try_from(table.order(&key).unwrap()).unwrap(),u32::try_from(table.len()).unwrap()] {emit(v);}
    }
    let lo=[-30,0,0];let hi=[29,0,0];
    let read=table.rows((lo,hi),|key,slot|{emit(key[0] as u32);emit(slot.place);emit(slot.layers);});
    emit(u32::try_from(read).unwrap());
    for (key,_) in table.sorted(){emit(key[0] as u32);}
}
