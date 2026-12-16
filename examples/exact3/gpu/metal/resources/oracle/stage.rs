mod stage {
    #[derive(Clone, Copy)]
    enum Kind {
        Buffer, Texture, TextureView, Sampler, ShaderModule,
        BindGroupLayout, BindGroup, PipelineLayout, RenderPipeline, ComputePipeline,
    }
    struct Device { fail_allocation: Option<usize>, flushed: bool }
    struct Refusal { command_index:u32, reason:String }
    struct Depth { write:bool, compare:u32 }
    #[allow(non_snake_case,non_upper_case_globals)]
    mod Compare { pub const Always:u32 = 7; }
    impl Device {
        fn finish_pipelines(&mut self,pending:&mut Vec<()>,_:&mut ()) -> Result<(),Refusal> {
            self.flushed=true;
            pending.clear();
            Ok(())
        }
        fn before(&mut self, kind: Kind, mut pending: Vec<()>) -> Result<(),Refusal> {
            let index=42;
            let mut staged=();
            // BEFORE
            Ok(())
        }
    }
    pub fn run() {
        use Kind::*;
        for kind in [Buffer,Texture,TextureView,Sampler,ShaderModule,BindGroupLayout,
                     BindGroup,PipelineLayout,RenderPipeline,ComputePipeline] {
            for budget in [None,Some(1),Some(2),Some(usize::MAX)] {
                for full in [false,true] {
                    let mut d=Device { fail_allocation:budget,flushed:false };
                    let err=d.before(kind,vec![();full as usize]).err();
                    if let Some(e)=&err {
                        assert_eq!(e.command_index,42);
                        assert_eq!(e.reason,"injected allocation failure");
                    }
                    println!("gm_test_stage(kind: {}, pending: {full}, budget: {}, flush: {}, refused: {}, left: {})",kind as u32,budget.unwrap_or(0),d.flushed,err.is_some(),d.fail_allocation.unwrap_or(0));
                }
            }
        }
        // BATCH
        for i in 1..=9 {
            for failed in [false,true] {
                let pending=vec![();i];
                let flush=/* FLUSH */;
                println!("gm_resources_flush(count: {i}, failed: {failed})=={flush}");
            }
        }
        for write in [true,false] {
            for compare in 0..8 {
                let s=Depth {write,compare};
                let depth=/* DEPTH */;
                println!("gm_resources_depth(write: {write}, compare: {compare})=={depth}");
            }
        }
        for write_mask in (0..32).chain([u32::MAX]) {
            struct Target { write_mask:u32 }
            let t=Target {write_mask};
            let mask=/* MASK */;
            println!("gm_resources_mask(mask: {write_mask})=={mask}");
        }
        for keys in [[0,1,2,3],[3,2,1,0],[0,u32::MAX,1,2],[4,2,3,0],[u32::MAX,0,2,1]] {
            for n in 0..=4 {
                let mut list=keys[..n].iter().copied().zip(0u32..).collect::<Vec<_>>();
                // SORT
                let mut answer=0u32;
                for (i,(_,idx)) in list.iter().enumerate() { answer |= idx << (8*i); }
                let [a,b,c,d]=keys;
                println!("gm_test_bind(a: {a}, b: {b}, c: {c}, d: {d}, n: {n}, expected: {answer})");
            }
        }
    }
}
