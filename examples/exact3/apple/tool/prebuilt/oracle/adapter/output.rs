// The path and file have slot zero in separate, per-claim host tables.
// This owner moves from Output to Publication. No clone of the file.
pub(super) struct OutputLoan {
    frame: [u64;10],
    file: Option<fs::File>,
}

impl OutputLoan {
    const NONE:u32=u32::MAX;

    pub(super) fn acquire(path:&Path)->Result<Self> {
        use std::sync::atomic::{AtomicU64,Ordering};
        static NEXT:AtomicU64=AtomicU64::new(1);
        let generation=NEXT.fetch_add(1,Ordering::Relaxed);
        let mut loan=Self{frame:[0;10],file:None};
        let mut op=k::at_prebuilt_output(&mut loan.frame,generation,0,0,Self::NONE,
            Self::NONE,Self::NONE,Self::NONE,Self::NONE).unwrap();
        loop {
            let reply=match op {
                1=>fs::create_dir_all(path).map_err(|e|e.to_string()),
                2=>fs::File::open(path).map(|f|loan.file=Some(f)).map_err(|e|e.to_string()),
                3=>loan.file.as_ref().unwrap().try_lock().map_err(|e|{
                    let reason=e.to_string();
                    let path=path.to_string_lossy();
                    k_text(|d|k::at_prebuilt_output_error(path.as_bytes(),reason.as_bytes(),d))
                }),
                4=>return Ok(loan),
                _=>unreachable!("invalid output operation {op}"),
            };
            let file=if loan.file.is_some(){0}else{Self::NONE};
            let failure=if reply.is_err(){0}else{Self::NONE};
            op=k::at_prebuilt_output(&mut loan.frame,generation,op,file,failure,
                Self::NONE,Self::NONE,Self::NONE,Self::NONE).unwrap();
            if op==6 {return Err(reply.unwrap_err().into())}
        }
    }

    fn publish(&mut self)->Result<()> {
        let generation=self.frame[0];
        let op=k::at_prebuilt_output(&mut self.frame,generation,4,Self::NONE,Self::NONE,0,1,2,3).unwrap();
        if op!=5 || self.frame[3..7]!=[0,1,2,3] {return Err("invalid resident output transfer".into())}
        Ok(())
    }
}
impl Drop for OutputLoan {
    fn drop(&mut self) {
        let generation=self.frame[0];
        let op=k::at_prebuilt_output(&mut self.frame,generation,7,Self::NONE,0,
            Self::NONE,Self::NONE,Self::NONE,Self::NONE).unwrap();
        assert_eq!(op,7);
        match self.frame[9] {
            0=>drop(self.file.take().unwrap()),
            0xffffffff=>assert!(self.file.is_none()),
            _=>unreachable!("invalid output release"),
        }
    }
}
