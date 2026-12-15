use super::*;

fn tables(id:u64) -> Tables {
    let mut t=Tables::default();
    t.roots.push(1);
    t.items.push(Item{node:Node{node:1,generation:1,..Default::default()},children:vec![]});
    t.sides.texts.insert(1,(Text{node:1,..Default::default()},id.to_string()));
    t
}

pub fn run() {
    let mut seed=123456;
    let mut p=Producer::new(1,1).unwrap();
    let mut ops=Vec::new();
    let mut values=Vec::new();
    let mut expected=Vec::new();
    let mut last=0;
    for _ in 0..10000 {
        let op=match random(&mut seed)%16 {
            0..=3=>0,4..=6=>1,7=>2,8..=13=>3,14=>4,_=>5
        };
        let value=if op==3 && random(&mut seed)%3!=0 {last} else {1+u64::from(random(&mut seed)%9)};
        ops.push(op);
        values.push(value);
        let result=match op {
            0=>p.offer(tables(value)).map(|_|None),
            1=>p.next(tables(value)),
            2=>Ok(p.take()),
            3|4=>p.acknowledge(&Acknowledgement{session:if op==3{1}else{2},generation:1,revision:value}).map(|_|None),
            _=>{p.refused();Ok(None)}
        };
        let mut row=[0;6];
        match result {
            Err(s)=>{
                let status=if s.starts_with("an acknowledgement from another session") {1}
                    else if s.contains("was published but not taken") {2}
                    else if s.contains("was replaced before it was taken"){3}
                    else if s.contains("was not published since the acknowledged one"){4}
                    else {panic!("{s}")};
                row[0]=status;
            }
            Ok(Some(r))=>{
                last=r.header.revision;
                row[1]=last;
                row[2]=r.header.base;
                row[3]=std::str::from_utf8(&r.utf8).unwrap().parse().unwrap();
            }
            _=>{}
        }
        row[4]=p.acknowledged_tables().map_or(0,|t|t.sides.texts[&1].1.parse().unwrap());
        row[5]=u64::from(p.based());
        expected.extend(row);
    }
    let mut got=vec![0;expected.len()];
    assert!(ffi::scene_producer_trace(&ops,&values,&mut got).unwrap());
    for (i,(a,b)) in expected.chunks_exact(6).zip(got.chunks_exact(6)).enumerate() {
        assert_eq!(a,b,"step {i}");
    }
    println!("10000 producer transitions matched");
}
