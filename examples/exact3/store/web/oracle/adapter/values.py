from pathlib import Path
here=Path(__file__).parent

def change_values(src,forward,replace):
    path=src/"native/runs/values.rs"
    s=forward(path.read_text(),{
        "encode":"""let mut b=vec![0;crate::run::POINTER];
            assert!(k::sw_detached_encode(self.file,self.offset,self.length,self.checksum,&mut b).unwrap());
            b""",
        "decode":"""let mut p=[0;4];
            if !k::sw_detached_decode(b,&mut p).unwrap(){
                return Err(damage("a pointer is not 20 bytes"))
            }
            Ok(Self{file:p[0] as u32,offset:p[1],length:p[2] as u32,checksum:p[3] as u32})""",
        "bit":"k::sw_detached_bit(self.file).unwrap()",
        "planned":(here/"gather.rs").read_text(),
        "advise":"""let mut pending=extents;
            loop {
                let n=k::sw_detached_advice(multiple,pending.len() as u32).unwrap() as usize;
                if n==0 {return}
                let (batch,rest)=pending.split_at(n);
                let _=files.advise(batch);
                #[cfg(any(test,feature="observe"))]
                {
                    let mut counts=self.counts.get();
                    counts.advised[0]+=1;
                    counts.advised[1]+=n as u64;
                    self.counts.set(counts);
                }
                pending=rest;
            }"""
    })
    s=replace(s,"check_value_range","""let f=files.get(&p.file);
        let reason=match k::sw_detached_range(f.is_some_and(|f| f.values),p.offset,p.length as u64,f.map_or(0,|f|f.end)).unwrap(){
            0=>return Ok(()),
            1=>"a pointer names no listed value file",
            2=>"a pointer names an empty value",
            3=>"a pointer names a value past the batch limit",
            4=>"a pointer names bytes past its value file's published end",
            _=>unreachable!()
        };
        Err(damage(reason))""",1)
    path.write_text(s+"\nuse crate::k;\n")
