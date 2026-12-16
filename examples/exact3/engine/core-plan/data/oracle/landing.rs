#[test]
fn cp_data_vectors_landing() {
    for view in [PLAIN, WINDOW] {
        let p = compiled(&ROWS.replace("FOR",view));
        for data in [false,true] {
            for select in [0,2048] {
                let count = match (data,select) {
                    (false,_) => delivered::mutations::<false,2048>(&p),
                    (true,0) => delivered::mutations::<true,0>(&p),
                    _ => delivered::mutations::<true,2048>(&p)
                };
                println!("VECTOR reserve {} {select} {} {count}",u32::from(data),p.mutations.len());
            }
        }
        for n in [0,1,10] {
            for same in [false,true] {
                let mut s = boot(view,LINKED);
                let cap = s.take_http().pop().unwrap().capability;
                let decoded = s.http_answer(cap,&body(&base(n))).unwrap();
                let Value::List(items) = &decoded else { panic!() };
                let mut reply = if same { Ok(decoded.clone()) } else { Ok(Value::list(items.to_vec())) };
                let (_,landed) = s.show(cap,&mut reply);
                println!("VECTOR landing {n} {} {} {}", u32::from(same),u32::from(landed),s.landings());
            }
        }
    }
}
