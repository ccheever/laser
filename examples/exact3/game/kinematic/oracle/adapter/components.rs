// Let Core's real Cursor resolve migration slots and type witnesses.
// K writes the saved component bytes used by world snapshots and hashes.
mod component_schema {
    use exact_game_core::{Data,Entity,math::Vec3};
    #[derive(Clone,Copy,Data)]
    #[data(name="exact.kinematic.body")]
    pub struct Body {pub on:u32}
    #[derive(Clone,Copy,Data)]
    #[data(name="exact.kinematic.riding")]
    pub struct Riding {pub ground:Entity,pub local:Vec3}
}
macro_rules! component_data {
    ($ty:ident,$this:ident,$writer:ident,$encode:block,$r:ident,$unpack:expr) => {
        const _:()={
            use exact_game_core::data as d;
            type Schema=component_schema::$ty;
            impl d::Named for $ty {const NAME:&'static str=<Schema as d::Named>::NAME;}
            impl d::SavedField for $ty {const INLINE:bool=<Schema as d::SavedField>::INLINE;}
            impl d::Data for $ty {
                fn encode(&$this,$writer:&mut d::Writer) $encode
                fn decode(reader:&mut d::Reader)->Result<Self,d::DecodeError>{
                    let $r=<Schema as d::Data>::decode(reader)?;
                    Ok($unpack)
                }
                fn skip(reader:&mut d::Reader)->Result<(),d::DecodeError>{<Schema as d::Data>::skip(reader)}
                fn shape()->d::Shape{<Schema as d::Data>::shape()}
                fn about()->d::About{<Schema as d::Data>::about()}
            }
        };
    };
}
component_data!(Body,self,w,{
    let mut dst=[0;24];
    laser_k::kin_components(self.on,0,0,0,0,0,&mut dst).unwrap();
    w.raw(&dst[..4]);
},row,Self{on:row.on});
component_data!(Riding,self,w,{
    let p=self.local;
    let mut dst=[0;24];
    let n=laser_k::kin_components(0,self.ground.index,self.ground.generation,
        p.x.to_bits(),p.y.to_bits(),p.z.to_bits(),&mut dst).unwrap();
    w.raw(&dst[4..n as usize]);
},row,Self{ground:row.ground,local:row.local});
