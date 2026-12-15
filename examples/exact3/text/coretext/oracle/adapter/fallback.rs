        let encode=|id:FontId| (u64::from(id.0)<<32)|u64::from(id.size().to_bits());
        let decode=|id:u64| FontId((id>>32) as u32).at_size(f32::from_bits(id as u32));
        let mut raw:Vec<_>=found.iter().flat_map(|(r,f,i)|[(r.start as u64)<<32|r.end as u64,encode(*f),*i as u64]).collect();
        let mut reply=vec![0;2*found.len().max(1)];
        let count=k::ct_fallback(text.len() as u32,encode(requested),&mut raw,&mut reply).unwrap() as usize;
        let span=|x:u64| (x>>32) as usize..x as u32 as usize;
        for (slot,row) in found.iter_mut().zip(raw.chunks_exact(3)){
            *slot=(span(row[0]),decode(row[1]),row[2] as usize);
        }
        let out:Vec<_>=reply[..2*count].chunks_exact(2).map(|row|(span(row[0]),decode(row[1]))).collect();
        if found.is_empty(){return out;}
