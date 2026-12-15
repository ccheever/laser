    let (tag,places):(u32,Vec<_>)=match point {
        Point::Add(_)=>(1,vec![]),Point::Put(_)=>(2,vec![]),
        Point::Set{fields,..}=>(3,fields.iter().map(|(place,_)|*place).collect()),
        Point::Remove(_)=>(4,vec![]),
    };
    let mut numbers=vec![0;places.len()];
    let request=k::eo_write(tag,&places,&mut numbers).unwrap();
    if cfg!(debug_assertions) && request>>31!=0 {panic!("attempt to add with overflow")}
    let request=request&0x7fff_ffff;
    let key=|text:&String|vec![records::Value::Text(text.clone())];
    let row=|fields:&[Field]|Row{shape,version:request>>8,fields:fields.iter().map(port_value).collect()};
    match (request,point) {
        (257,Point::Add(fields))=>Write::Add(row(fields)),
        (258,Point::Put(fields))=>Write::Put(row(fields)),
        (515,Point::Set{key:k,fields})=>Write::Set {
            key:key(k),
            fields:numbers.into_iter().zip(fields.iter().map(|(_,value)|port_value(value))).collect(),
        },
        (516,Point::Remove(k))=>Write::Remove(key(k)),
        _=>unreachable!(),
    }
