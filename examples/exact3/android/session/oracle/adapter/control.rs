    pub fn control_record(&self) -> Vec<u8> {
        // The wire counts the complete field. Each loan covers at most
        // one MiB, including the expanded little-endian sequence list.
        const PART:usize=1<<20;
        let mut bytes = Vec::new();
        let mut write = |emit: &dyn Fn(&mut [u8]) -> u64| {
            let size = usize::try_from(emit(&mut [])).unwrap();
            let start = bytes.len();
            bytes.resize(start.checked_add(size).unwrap(), 0);
            assert_eq!(usize::try_from(emit(&mut bytes[start..])).unwrap(), size);
        };
        let loan = self.revision.as_ref().ok().and_then(Option::as_ref);
        let ticket = loan.map_or(0, |l| l.ticket);
        let diagnostic = self.revision.as_ref().err().map_or("", String::as_str);
        write(&|dst| ffi::and_control_head(loan.is_some(), ticket as u64, (ticket>>64) as u64,
            self.notifications.len() as u64, diagnostic.len() as u64,dst).unwrap());
        for src in diagnostic.as_bytes().chunks(PART) {
            write(&|dst|ffi::and_text_part(src,dst).unwrap());
        }
        for note in &self.notifications {
            let (kind,code,seq,text,fix,unrun):(_,_,_,&str,&str,&[u64]) = match note {
                Notification::Verdict{sequence,verdict} => (0,*verdict as u32,*sequence,verdict.fix(),"",&[]),
                Notification::Opened{sequence,result:Ok(url)} => (1,0,*sequence,url,"",&[]),
                Notification::Opened{sequence,result:Err(r)} => (2,r.reason as u32,*sequence,&r.detail,r.fix,&[]),
                Notification::Stopped{panicked,unrun} => (3,*panicked as u32,0,"","",unrun),
            };
            write(&|dst|ffi::and_notice_head(kind,code,seq,text.len() as u64,unrun.len() as u64,dst).unwrap());
            for step in 0.. {
                match ffi::and_part(kind,step).unwrap() {
                    0=>break,
                    op @ (1|3)=>{
                        let field=if op==1 {text} else {fix};
                        for src in field.as_bytes().chunks(PART) {
                            write(&|dst|ffi::and_text_part(src,dst).unwrap());
                        }
                    }
                    2=>write(&|dst|ffi::and_fix_head(fix.len() as u64,dst).unwrap()),
                    4=>for src in unrun.chunks(PART/8) {
                        write(&|dst|ffi::and_sequences(src,dst).unwrap());
                    },
                    _=>unreachable!()
                }
            }
        }
        bytes
    }
}

