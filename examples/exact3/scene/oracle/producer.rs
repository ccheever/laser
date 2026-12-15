use super::*;

fn tables(id:u64) -> Tables {
    let mut t=Tables::default();
    t.roots.push(1);
    t.items.push(Item{node:Node{node:1,generation:1,..Default::default()},children:vec![]});
    t.sides.texts.insert(1,(Text{node:1,..Default::default()},id.to_string()));
    t
}

pub fn reference(n: usize) -> (Vec<u32>,Vec<u64>,Vec<u64>) {
    let mut seed=123456;
    let mut p=Producer::new(1,1).unwrap();
    let mut ops=Vec::new();
    let mut values=Vec::new();
    let mut expected=Vec::new();
    let mut last=0;
    let mut loan=None;
    let projected=[(5,0),(10,1),(3,0),(7,0),(0,2),(9,1),(9,2),(3,0),
                   (7,0),(8,0),(6,0),(6,0),(3,0),(7,0),(6,0),(3,0)];
    let extra=if n==192 {projected.len()} else {0};
    for i in 0..n+extra {
        let op=match random(&mut seed)%16 {
            0..=3=>0,4..=6=>1,7=>2,8..=13=>3,14=>4,_=>5
        };
        let value=if op==3 && random(&mut seed)%3!=0 {last} else {1+u64::from(random(&mut seed)%9)};
        let (op,value)=if i<n {(op,value)} else {
            let (op,id)=projected[i-n];
            (op,if op==3{last}else{id})
        };
        ops.push(op);
        values.push(value);
        let result=match op {
            0=>p.offer(tables(value)).map(|_|None),
            1=>p.next(tables(value)),
            2=>Ok(p.take()),
            3|4=>p.acknowledge(&Acknowledgement{session:if op==3{1}else{2},generation:1,revision:value}).map(|_|None),
            6=>p.effect_revision().map(Some),
            7=>{loan=p.take_acknowledged_tables();Ok(None)},
            8=>{p.restore_acknowledged_tables(loan.take().unwrap());Ok(None)},
            9=>p.walked_from(loan.as_ref(),tables(value)),
            10=>p.walked(tables(value)),
            _=>{p.refused();Ok(None)}
        };
        let mut row=[0;6];
        match result {
            Err(s)=>{
                let status=if s.starts_with("an acknowledgement from another session") {1}
                    else if s.contains("was published but not taken") {2}
                    else if s.contains("was replaced before it was taken"){3}
                    else if s.contains("was not published since the acknowledged one"){4}
                    else if s.contains("acknowledge the revision in flight"){8}
                    else if s.contains("supply the last projection"){9}
                    else {panic!("{s}")};
                row[0]=status;
            }
            Ok(Some(r))=>{
                last=r.header.revision;
                row[1]=last;
                row[2]=r.header.base;
                if op!=6 {row[3]=std::str::from_utf8(&r.utf8).unwrap().parse().unwrap();}
            }
            _=>{}
        }
        row[4]=p.acknowledged_tables().map_or(0,|t|t.sides.texts[&1].1.parse().unwrap());
        row[5]=u64::from(p.based());
        expected.extend(row);
    }
    (ops,values,expected)
}
