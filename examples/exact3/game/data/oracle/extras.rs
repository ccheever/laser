use super::*;
pub fn cases(){
    use refusal::Argument::*;
    for (id,code,arguments) in [
        (10,"E0010",vec![Float(33),Float(45)]),(11,"E0011",vec![Float64(33),Float64(45)]),
        (12,"E0012",vec![Unsigned(33)]),(1201,"E1201",vec![Unsigned(33)]),
        (1202,"E1202",vec![Unsigned(33)]),(1203,"E1203",vec![Text("é")]),
        (1204,"E1204",vec![Owned("é".into())]),(1205,"E1205",vec![])]{
        let mut w=Writer::new();w.u32(id);w.u64(33);w.u64(45);w.str("é");
        refusal::Refusal{code,arguments}.write(|b|{w.raw(b);Ok::<_,()>(())}).unwrap();
        emit("refusal",w);
    }
    for text in ["","é","éét","😀","😀😀"]{
        let mut w=Writer::new();w.str(text);
        let x=Str::<4>::new(text);
        match x{
            Ok(s)=>{outcome(&mut w,None,s.as_str().len());w.raw(s.as_str().as_bytes());}
            Err(e)=>outcome(&mut w,Some(e),0)
        }
        emit("fixed",w);
    }
    for row in [b"".as_slice(),b"x",b"\xff\0hello\0"]{
        for step in [renamed(41,42),dropped(41)]{
            let mut r=Reader::new(row);let mut dst=Writer::new();
            let keep=step.rewrite(&mut r,&mut dst).unwrap();
            let mut w=Writer::new();w.u64(step.source());w.u64(step.destination().unwrap_or(0));w.bytes(row);
            w.bool(keep);w.len(r.position());w.bytes(dst.as_bytes());emit("rewrite",w);
        }
    }
    let mut w=Writer::new();w.raw(&DESCRIBED);w.bool(matches!(About::plain(),About::Plain));
    w.bool(<u8 as SavedField>::INLINE);w.bool(<Shared<u8> as SavedField>::INLINE);
    emit("metadata",w);
    for seed in [0,1,7,128,1024]{
        let mut held=OrderedMap::new();
        for i in (0..seed).rev(){held.insert(i,i*2);}
        let arrivals=[1,1,2,2,2,3,3,5,5];
        let mut w=Writer::new();w.u32(seed);w.len(arrivals.len());
        let mut spare=OrderedMap::new();
        spare.merge_at(&held,arrivals.len(),arrivals.iter().zip(0u32..),|key,v,before,after,equal|{
            w.u32(*key);w.u32(v);w.u32(before.map_or(u32::MAX,|x|*x.0));w.u32(after.map_or(u32::MAX,|x|*x.0));w.bool(equal);v
        });
        w.len(spare.len());
        for (k,v) in spare.iter(){w.u32(*k);w.u32(*v);}
        emit("merge",w);
    }
}
