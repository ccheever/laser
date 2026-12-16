
#[derive(Default)]
struct Watch(Vec<(u32,u32)>);
impl Observer for Watch {
    fn touch(&mut self,id:u32,entries:&[Entry]){
        self.0.push((id,entries.len() as u32));
    }
}

fn example(i:u32)->Entry {
    Entry((u64::from(i)*2+2,Owner::Entity(exact_game_core::Entity{index:i,generation:2}),3),i)
}
pub fn exercise() {
    let mut seed=0x273611u32;
    let mut rng=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed};
    let mut chunks=Chunks::default();
    let mut order=Mirror::new(&[0;4]);
    let mut list=List::default();
    let mut live=Vec::new();
    let mut hash=0xd000ad91u64;
    let mut feed=|word:u64|{hash=hash.wrapping_mul(1099511628211)^word;};
    for i in 0..4000u32 {
        let mut watch=Watch::default();
        let fault=i%173==81;
        let marked=if i<1800 {
            let mut e=example(i);
            if i>=1025{e.0.0=u64::from(rng()%2400);}
            if i%5==2 {
                e.0.1=Owner::Instance{scope:(i%3,i%5),key:std::rc::Rc::from(i.to_le_bytes().as_slice())};
            }
            live.push(e.clone());
            list.insert(e,&mut chunks,&mut watch,&mut order,fault)
        } else if i<2200{
            let j=rng() as usize%live.len();
            let old=live[j].clone();
            let key=if i%3==2 {old.0.0} else {u64::from(rng()%2048)};
            live[j].0.0=key;
            list.rekey(old,key,&mut chunks,&mut watch,&mut order,fault)
        } else {
            let j=rng() as usize%live.len();
            let old=live.swap_remove(j);
            list.remove(old,&mut chunks,&mut watch,&mut order,fault)
        };
        feed(marked);
        feed(list.len() as u64);
        feed(chunks.high() as u64);
        feed(list.directory_moves);
        for (id,count) in watch.0 {feed((u64::from(id)<<32)|u64::from(count));}
        if !live.is_empty(){
            let e=&live[(i as usize)%live.len()];
            feed(list.position(e) as u64);
            let (id,bucket)=list.bucket(e);
            feed(id as u64);
            feed(bucket.len() as u64);
        }
        if i%19==0 || live.is_empty() {
            let before=list.planning_work();
            for (a,b) in list.spans(&(200..1500)){feed((u64::from(a)<<32)|u64::from(b));}
            feed(list.planning_work()-before);
            for slot in list.iter(){feed(u64::from(slot));}
            order.drain(|start,bytes|{
                feed(u64::from(start));
                for word in bytes.chunks_exact(4) {feed(u64::from(u32::from_le_bytes(word.try_into().unwrap())))}
            });
        }
    }
    assert_eq!(chunks.high(),0);
    assert_eq!(list.len(),0);
    super::words("stream",&[hash as u32,(hash>>32) as u32]);
}

pub fn decisions() {
    for (size,following,place) in [
        (0,0,0),(1,0,0),(1,1,0),(2,0,1),(2,3,0),(100,157,20),(100,158,45),
        (128,128,127),(256,1,0),(511,0,511),(512,0,0),(512,0,255),(512,1,256),
        (512,128,383),(512,0,511),(512,0,512),
    ] {
        for (op,rest) in [(1,false),(1,true),(2,false),(2,true),(3,false)] {
            if op!=1 && place>=size {continue;}
            let mut list=List::default();
            let mut pool=Chunks::default();
            let mut mirror=Mirror::new(&[0;4]);
            let mut watch=Watch::default();
            for (base,n) in [(0,size),(size,following)] {
                if n>0 {
                    let id=pool.take(&mut mirror);
                    list.chunks.push(Chunk{id,entries:(base..base+n).map(example).collect()});
                    list.len+=n;
                }
            }
            let mut entry=example(place);
            let marked=match op {
                1=>{entry.0.0-=1;list.insert(entry,&mut pool,&mut watch,&mut mirror,rest)},
                2=>list.remove(entry,&mut pool,&mut watch,&mut mirror,rest),
                _=>{let sort=entry.0.0;list.rekey(entry,sort,&mut pool,&mut watch,&mut mirror,rest)},
            };
            let mut row=vec![op,rest as u32,size,following,place,list.len,marked as u32,list.directory_moves as u32,watch.0.len() as u32];
            for (id,n) in watch.0 {row.extend([id,n]);}
            row.resize(13,0);
            super::words("edits",&row);
        }
    }
    let mut pool=Chunks::default();
    let mut mirror=Mirror::new(&[0;4]);
    for id in [9,9,9,9,1,3,9,9,0,1,2,9] {
        let result=if id==9 {pool.take(&mut mirror)} else {pool.give(id);id};
        super::words("pool",&[id,result,pool.high(),mirror.len()]);
    }
    let mut owners=Vec::new();
    for (kind,a,b,key) in [(0,1,0,&b""[..]),(0,1,2,b""),(0,2,1,b""),(1,0,1,b""),
                           (1,0,1,b"a"),(1,0,1,b"aa"),(1,0,1,b"b"),(1,0,2,b"b"),(1,9,1,b"\xff")] {
        let owner=if kind==0{Owner::Entity(exact_game_core::Entity{index:a,generation:b})}
                  else{Owner::Instance{scope:(a,b),key:std::rc::Rc::from(key)}};
        let mut bytes=[0;4];bytes[..key.len()].copy_from_slice(key);
        owners.push((owner,[kind,a,b,key.len() as u32,u32::from_le_bytes(bytes)]));
    }
    for (i,(owner,desc)) in owners.iter().enumerate(){
        for (j,(other,d)) in owners.iter().enumerate(){
            for (a,b,pa,pb) in [(u64::MAX,u64::MAX,3,3),(2,2,0,65535),(0,u64::MAX,0,0),(4,3,1,0),(2,2,2,1)] {
                if i!=j && (a!=b || pa!=pb) {continue;}
                let left=Entry((a,owner.clone(),pa),57);
                let right=Entry((b,other.clone(),pb),12);
                let mut row=vec![a as u32,(a>>32) as u32,pa as u32];
                row.extend(desc);row.extend([b as u32,(b>>32) as u32,pb as u32]);row.extend(d);
                row.push((left.cmp(&right) as i32+1) as u32);
                super::words("compare",&row);
            }
        }
    }
}

pub fn harvest_rows() {
    let mut list=List::default();
    let mut chunks=Chunks::default();
    let mut order=Mirror::new(&[0;4]);
    let mut expected=Vec::new();
    for (verb,id,sort) in [(3,2,20),(3,4,40),(3,3,30),(3,1,10),(10,2,21),(7,3,30),(7,1,10),(7,4,40),(7,2,21)] {
        let mut e=example(id);
        e.0.0=sort;
        let slot=if verb==3 {
            list.insert(e.clone(),&mut chunks,&mut (),&mut order,false);
            let slot=list.position(&e);
            expected.insert(slot as usize,e);
            slot
        } else {
            let at=expected.iter().position(|row|row.1==id).unwrap();
            let old=expected.remove(at);
            if verb==10 {
                list.rekey(old,sort,&mut chunks,&mut (),&mut order,false);
                expected.insert(at,e);
            } else {
                list.remove(old,&mut chunks,&mut (),&mut order,false);
            }
            at as u32
        };
        let mut row=vec![verb,id,sort as u32,slot,list.len()];
        if let Some(head)=expected.first() {
            for entry in list.bucket(head).1 {
                let Owner::Entity(owner)=&entry.0.1 else {unreachable!()};
                row.extend([entry.0.0 as u32,owner.index,entry.0.2 as u32,entry.1]);
            }
        }
        row.resize(21,0);
        super::words("rows",&row);
    }
}
