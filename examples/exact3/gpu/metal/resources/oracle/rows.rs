mod rows {
    struct TextureUsage(u32);
    impl TextureUsage {
        const TRANSIENT: Self = Self(16);
        fn contains(&self, other:Self) -> bool { self.0 & other.0 == other.0 }
    }
    struct Desc { usage: TextureUsage }
    struct Texture { raw: (), levels:u32, desc:Desc }
    struct Handle { index: u32 }
    struct ViewData { raw: (), texture:u32, base_mip:u32, mip_count:u32, transient:bool }
    enum Object { View(ViewData) }
    enum Bound { Buffer((), usize, u64), Texture(()), Sampler(()) }
    enum BindingResource { Buffer(Handle,u64,u64), Texture(Handle), Sampler(Handle) }
    struct Resources;
    impl Resources {
        fn buffer(&self,_:u32) {}
        fn view(&self,_:u32) {}
        fn sampler(&self,_:u32) {}
    }
    pub fn run() {
        for usage in [0,15,16,17,32,63] {
            for mip in [false,true] {
                let tex=Texture {raw:(),levels:9,desc:Desc{usage:TextureUsage(usage)}};
                let texture=Handle{index:u32::MAX};
                let t=&texture;
                let (base_mip,mip_count)=(&2,&4);
                let raw=();
                let Object::View(view)=if mip {
                    // MIP
                } else {
                    // FULL
                };
                println!("gm_test_view(mip: {mip}, usage: {usage}, texture: {}, base: 2, levels: {}, count: 4, first: {}, size: {}, transient: {})",view.texture,tex.levels,view.base_mip,view.mip_count,view.transient as u32);
            }
        }
        let r=Resources;
        for index in [0,u32::MAX] {
            let h=|| Handle{index};
            for (kind,value) in [BindingResource::Buffer(h(),u64::MAX-42,42),BindingResource::Texture(h()),BindingResource::Sampler(h())].into_iter().enumerate() {
                let bound=match value {
                    // BOUND
                };
                let (start,length)=match bound {
                    Bound::Buffer(_,off,size)=>(off,size),
                    Bound::Texture(_) | Bound::Sampler(_)=>(0,0)
                };
                println!("gm_test_bound(kind: {kind}, index: {index}, binding: 27, offset: {}, size: 42, start: {start}, length: {length})",u64::MAX-42);
            }
        }
    }
}
