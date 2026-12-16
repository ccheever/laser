mod lazy {
    struct IndirectClamp { pipeline: Option<u64> }
    struct MetalCounters(u64,u64);
    impl MetalCounters {
        fn libraries_loaded(&mut self,n:u64){ self.0+=n; }
        fn pipelines_created(&mut self,n:u64){ self.1+=n; }
    }
    const CLAMP_METALLIB: &[u8] = &[];
    const CLAMP_FUNCTION: &str = "exact_clamp_indexed_indirect";
    mod ffi {
        pub fn load_clamp_pipeline(raw:&bool,_:&[u8],_:&str) -> Result<u64,String> {
            if *raw { Ok(42) } else { Err("load".into()) }
        }
    }
    pub fn run() {
        for prefix in 0..4 {
            let mut p = IndirectClamp { pipeline:None };
            let mut count = MetalCounters(0,0);
            for i in 0..4 {
                let ok=i==prefix;
                let result=p.pipeline(&ok,&mut count).is_ok();
                assert_eq!(count.0,count.1);
                println!("gm_test_lazy(success: {prefix}, stop: {i}, ok: {result}, charged: {})",count.0);
            }
        }
    }
    impl IndirectClamp {
