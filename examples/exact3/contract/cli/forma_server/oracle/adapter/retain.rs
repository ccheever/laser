        let known=self.known(&key);
        let hit=self.synthetic.as_ref().is_some_and(|(k,_,_)|*k==key);
        match crate::fs_ffi::cli_forma_known(known,hit,false).unwrap(){
            0=>return None,
            1=>return Some(self.synthetic.as_ref().unwrap().1.clone()),
            _=>{}
        }
        let sources=self.sources_key();
        let reuse=self.kept.as_ref().is_some_and(|(k,_)|*k==sources);
        let old=self.kept.take();
        let kept=match crate::fs_ffi::cli_forma_known(true,false,reuse).unwrap() {
            2=>old.map(|(_,kept)|kept),
            _=>None
        };
