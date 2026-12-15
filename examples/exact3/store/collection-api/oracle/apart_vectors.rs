use super::*;
pub fn run() {
    let a=APART.unwrap();
    let mut random=12345678;
    for scalar in [Scalar::Text,Scalar::Bytes] {
        let c=Collection {id:7,holding:Holding::Windowed,shape:2,version:3,
            fields:&[Field{number:1,scalar:Scalar::Unsigned,nullable:false,apart:None},
                Field{number:9,scalar,nullable:true,apart:APART}],
            primary:&[1],order:&[],prefix_len:0};
        let key=b"C\x01\0\0\0\x07\x01key".to_vec();
        let d=Descriptor{sources:&[],collections:std::slice::from_ref(&c)};
        for n in [0,1,55,56,64,65,257] {
            let bytes:Vec<_>=(0..n).map(|_|(next(&mut random)%128) as u8).collect();
            let v=if scalar==Scalar::Text { Value::Text(String::from_utf8(bytes.clone()).unwrap()) }else{Value::Bytes(bytes.clone())};
            let row=Row{shape:2,version:3,fields:vec![Value::Unsigned(2),v]};
            let x=[spec(&d),wire(&key),wire(&row)].concat();
            let p=(a.stored)(&c,&key,&row,&[]).unwrap();
            let mut answer=wire(&p.writes[0].0);
            answer.extend(wire(&p.writes[0].1));
            let mut b=vec![];
            (a.encode)(&p.body,&p.summaries,&mut b).unwrap();
            answer.extend(wire(&b));
            let (mut body,sums)=(a.decode)(&mut &b[..]).unwrap();
            answer.extend(wire(&(a.position)(&c,&body,&sums).unwrap()));
            let held=(a.stored)(&c,&key,&row,&sums).unwrap();
            answer.push(held.writes.len() as u8);
            answer.push((a.same)(&body,&sums,&held.body,&held.summaries) as u8);
            let mut damaged=bytes.clone();
            if n==0 { damaged.push(1) } else { damaged[0]^=1; }
            answer.push((a.fill)(scalar,&sums[0],damaged).is_some() as u8);
            answer.push((a.complete)(&c,&mut body.clone(),&sums,&[None],None).unwrap() as u8);
            answer.push((a.complete)(&c,&mut body.clone(),&sums,&[None],Some((&row,&sums))).unwrap() as u8);
            answer.push((a.fill_row)(&c,Some((&mut body,&sums)),&mut vec![Some(bytes)].into_iter()) as u8);
            answer.extend(wire(&body));
            let mut cleared=row.clone();
            cleared.fields[1]=Value::Null;
            let deleted=(a.stored)(&c,&key,&cleared,&sums).unwrap();
            answer.extend(wire(&deleted.writes[0].1));
            emit(55,&x,0,&answer);
        }
    }
}
