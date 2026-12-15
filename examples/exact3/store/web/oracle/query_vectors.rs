fn query_vectors() {
    use super::super::{case,example,values::Pointer,write::Encoder,Fixture,RunFile};
    use crate::space::literal;
    let build=|p:&mut Parts,host:&mut Fixture,seq:&[u8],size:usize|{
        let mut images=super::super::super::run_header(0,123,false);
        let mut values=super::super::super::run_header(0,124,true);
        images.resize(4096,0);
        values.resize(4096,0);
        for at in 0..3 {
            let mut writer=Encoder::new(p.wide.clone());
            let mut used=false;
            for (j,&mode) in seq.iter().enumerate(){
                if mode==0 || mode/4!=at{continue}
                let key=[j as u8+1];
                let kind=mode%4;
                let data=vec![key[0];if kind==3{size}else{1}];
                let value=match kind{
                    1=>Some(data),
                    2=>None,
                    3=>{
                        let pointer=Pointer{file:10,offset:values.len() as u64,length:size as u32,checksum:crate::format::checksum(&[&data])};
                        values.extend(data);
                        values.push(0);
                        Some(pointer.encode())
                    }
                    _=>unreachable!()
                };
                writer.push(&key,value.as_deref(),None,kind==3).unwrap();
                used=true;
            }
            if !used{continue}
            let (bytes,mut part,_)=writer.finish(1).unwrap();
            part.file=9;
            part.offset=images.len() as u64;
            images.extend(bytes);
            p.list.push(Run::new(Ref{file:9,offset:4096,checksum:0},Sums::of(&part),Some(vec![part])));
        }
        let mut value_file=RunFile::stated(10,124,values.len() as u64,0);
        value_file.values=true;
        p.files.insert(9,RunFile::stated(9,123,images.len() as u64,0));
        p.files.insert(10,value_file);
        host.bytes.borrow_mut().insert(9,images);
        host.bytes.borrow_mut().insert(10,values);
    };
    for i in 0..60 {
        let mut store=example();
        let p=store.parts.as_mut().unwrap();
        let mut host=Fixture::new();
        let seq=[1,2,3,5,6,7,9,10,11,0];
        build(p,&mut host,&seq,17);
        let j=i%10;
        let key=[j as u8+1];
        let room=[0,4151,4215,4216,5000,524288][i/10];
        p.read.set(524288-room);
        let mut at=0;
        let held=p.may_hold(&mut host,&mut at,&key).unwrap();
        case("iqmay",i);
        println!("\treturn sw_test_iq_may(key: {}, room: {room}, at: {at}, answer: {}, stalled: {})",key[0],held.map_or(2,u32::from),p.read_stalled.get());
        p.start_reading();
        let value=p.get(&mut host,&key).unwrap();
        case("iqget",i);
        println!("\treturn sw_test_iq_get(key: {}, size: {}, result: {})",key[0],value.as_ref().map_or(0,Vec::len),value.as_ref().map_or(0,|v|v[0]));
    }
    for i in 0..32 {
        let mut store=example();
        let p=store.parts.as_mut().unwrap();
        let mut host=Fixture::new();
        let count=[0,1,2,3,5,16,63,64,65,66,100,131][i%12];
        let size=if i<24{7}else{[524288,524289,1048577,349525,349526,262144,16384,16385][i-24]};
        let seq:Vec<u8>=(0..count).map(|j|{
            if i<12{3}
            else if i<24{[7,1,0,3,11,2,6,5][j%8]}
            else{3+4*(j%3) as u8}
        }).collect();
        build(p,&mut host,&seq,size);
        let keys:Vec<_>=(0..count).map(|j|[j as u8+1]).collect();
        let mut requests:Vec<_>=keys.iter().enumerate().map(|(i,k)|(&k[..],count-1-i)).collect();
        let mut answers=vec![None;count];
        p.points(&mut host,&mut requests,&mut answers).unwrap();
        let kept:Vec<_>=requests.iter().map(|(_,i)|*i as u8).collect();
        let data:Vec<_>=answers.iter().map(|v|v.as_ref().map_or(0,|b|b[0])).collect();
        let groups:Vec<_>=host.advice.borrow().iter().map(|n|*n as u8).collect();
        let mut compact=seq.clone();
        let mut next=0;
        for at in 0..3{
            if seq.iter().any(|&q|q!=0 && q/4==at){
                for (q,&orig) in compact.iter_mut().zip(&seq){if orig!=0 && orig/4==at{*q=4*next+orig%4;}}
                next+=1;
            }
        }
        case("iqbatch",i);
        println!("\treturn sw_test_iq_batch(seq: {}, size: {size}, runs: {}, wanted: {}, kept: {}, advice: {})",literal(&compact),p.list.len(),literal(&data),literal(&kept),literal(&groups));
        range_vectors(p,&host,&seq,size,i);
    }
    for i in 0..24 {
        let mut store=example();
        let p=store.parts.as_mut().unwrap();
        let mut host=Fixture::new();
        let n=[0,1,2,9,31,64][i%6];
        let mut order:Vec<_>=(0..n).rev().collect();
        if n>0{order.rotate_left((i/6)%n)}
        let pack=|v:&[usize]|literal(&v.iter().map(|n|*n as u8).collect::<Vec<_>>());
        let before=pack(&order);
        let mut missing=vec![None;n];
        let failed=p.gather_window(&mut host,&mut missing,&mut order,true).is_err();
        case("iqwindow",i);
        println!("\treturn sw_test_iq_window(before: {before}, after: {}, failed: {failed})",pack(&order));
    }
}
