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
    s=forward(path.read_text(),{
        "account":"""#[cfg(any(test,feature="observe"))]
        let immediate=self.seed==super::Seed::DropsAsMet;
        #[cfg(not(any(test,feature="observe")))]
        let immediate=false;
        for change in changes{
            if !k::sw_value_through(&change.key,through.unwrap_or_default(),through.is_some(),immediate).unwrap(){continue}
            self.take_staged(&[(change.file,0)],super::spare::VALUES);
            let f=self.files.get_mut(&change.file);
            let mut live=[f.as_ref().map_or(0,|f|f.referenced)];
            let valid=f.as_ref().is_some_and(|f|f.values);
            match k::sw_value_account(&mut live,valid,change.bytes<0,change.bytes.unsigned_abs()).unwrap(){
                0=>f.unwrap().referenced=live[0],
                1=>return Err(damage("a pointer names a run file not of values")),
                2=>return Err(damage("a value file's referenced bytes fall below zero")),
                _=>unreachable!()
            }
        }
        Ok(())""",
        "values":(here/"value_reads.rs").read_text(),
        "check_value":"""#[cfg(any(test,feature="observe"))]
        let skip=self.seed==super::Seed::UncheckedValues;
        #[cfg(not(any(test,feature="observe")))]
        let skip=false;
        let actual=if skip{0}else{checksum(&[value])};
        if k::sw_value_valid(expected,actual,skip).unwrap(){Ok(())}
        else{Err(damage("a value fails its pointer's checksum"))}""",
        "plan_reads":"""#[cfg(any(test,feature="observe"))]
        let (alone,tight,uncharged)=(self.seed==super::Seed::ValuesReadAlone,self.seed==super::Seed::NoGaps,self.seed==super::Seed::GapsUncharged);
        #[cfg(not(any(test,feature="observe")))]
        let (alone,tight,uncharged)=(false,false,false);
        let mut limits=[0;2];
        let joined=k::sw_value_limits(window.unwrap_or(0),window.is_some(),alone,tight,uncharged,&mut limits).unwrap();
        Gather::planned(&self.files,pointers,Joins{joined,gap:limits[0],total:limits[1]})"""
    })
    s=s.replace("count: Vec<usize>,","order:Vec<u32>,\n    count: Vec<u32>,").replace("left: Vec<usize>,","left: Vec<u32>,")
    start=s.index("        let Some(value) = value else")
    end=s.index("        #[cfg(",start)
    s=s[:start]+s[end:]
    start=s.index("        if form != Form::Log")
    end=s.index("        let apart = out.apart",start)
    s=s[:start]+"""        match k::sw_value_form(value.is_some(),form==Form::Log,form==Form::Pointer,value.as_ref().map_or(0,|v|v.len() as u64),apart as u64,never).unwrap(){
            0=>return Ok((value,false)),
            1=>return Ok((value,true)),
            2=>(),
            _=>unreachable!()
        }
        let value=value.unwrap();
"""+s[end:]
    s=s.replace("if gather.count[extent] == 1 || matches!(gather.read[extent], Extent::Short) {","""let route=k::sw_value_route(gather.count[extent],matches!(gather.read[extent],Extent::Unread),matches!(gather.read[extent],Extent::Short)).unwrap();
        if route==0 {""").replace("if matches!(gather.read[extent], Extent::Unread) {","if route==1 {")
    start=s.index("        gather.left[extent] -= 1;")
    end=s.index("        let Extent::Read",start)
    s=s[:start]+"""        let spent=k::sw_value_lend(&mut gather.left,extent as u32).unwrap();
        assert_ne!(spent,u32::MAX);
        gather.spent=spent.checked_sub(1).map(|id|id as usize);
"""+s[end:]
    path.write_text(s)
