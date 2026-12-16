        use crate::attribute_path::{Loan, value};
        let shapes=&self.types.shapes;
        let mut loan=Loan::new(args,shapes);
        let mut heap=vec![0;1024];
        let mut bytes=vec![0;512];
        let size=loop {
            let word=cl_ffi::cl_routes_expand(&loan.p,loan.name.as_bytes(),loan.args.as_bytes(),
                loan.kinds.as_bytes(),loan.table.as_bytes(),&mut heap,&mut bytes).unwrap();
            if word==u64::MAX {
                let grow=|n:usize|n.saturating_mul(2).min(u32::MAX as usize);
                let (words,text)=(grow(heap.len()),grow(bytes.len()));
                assert!(words>heap.len() || text>bytes.len(),"path exceeds both ABI workspaces");
                heap.resize(words,0);
                bytes.resize(text,0);
                continue;
            }
            let status=(word>>32) as u32;
            let at=(status/8) as usize;
            if status==0 {break word as u32 as usize}
            let (id,span)=match status%8 {
                1=>("route-unknown",span),
                2=>("route-query-duplicate",args[at].span()),
                3=>("type-argument",args[at].span()),
                4=>("type-argument",value(&args[at]).span()),
                5=>("route-query-unknown",args[at].span()),
                6 if status!=u32::MAX-1=>{
                    let ty=contract_types::infer(value(&args[at]),scope,shapes)
                        .map_err(|e| LowerError{id:e.id,message:e.message,span:e.span})?;
                    loan.reply(at,&ty);
                    continue;
                }
                _=>panic!("invalid checked path loan"),
            };
            return Err(LowerError{id,message:String::from_utf8(bytes[..word as u32 as usize].to_vec()).unwrap(),span});
        };
        let pieces=&heap[1..1+3*heap[0] as usize];
        let bytes=&bytes[..size];
        let parts=pieces.chunks_exact(3).map(|p|{
            let at=p[1] as usize;
            match p[0] {
                0=>PathPart::Text(String::from_utf8(bytes[at..at+p[2] as usize].to_vec()).unwrap()),
                1=>PathPart::Segment(&args[at]),
                2=>PathPart::Query(value(&args[at])),
                _=>unreachable!(),
            }
        }).collect::<Vec<_>>();
