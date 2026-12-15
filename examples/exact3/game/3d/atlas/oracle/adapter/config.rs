use g3_native as k;
impl Default for LocalShadows {fn default()->Self{Self::new()}}
fn unpack(c:k::G3LocalShadows)->LocalShadows{
    LocalShadows{atlas_size:c.atlas_size,tile_size:c.tile_size,max_tiles:c.max_tiles,bias:f32::from_bits(c.bias),normal_bias:f32::from_bits(c.normal_bias)}
}
impl LocalShadows{
    fn raw(&self)->k::G3LocalShadows {
        k::G3LocalShadows{atlas_size:self.atlas_size,tile_size:self.tile_size,max_tiles:self.max_tiles,bias:self.bias.to_bits(),normal_bias:self.normal_bias.to_bits()}
    }
    pub fn new()->Self{unpack(k::g3_atlas_config().unwrap())}
    pub fn atlas_size(self,n:u32)->Self{unpack(k::g3_atlas_set(&self.raw(),0,n).unwrap())}
    pub fn tile_size(self,n:u32)->Self{unpack(k::g3_atlas_set(&self.raw(),1,n).unwrap())}
    pub fn max_tiles(self,n:u32)->Self{unpack(k::g3_atlas_set(&self.raw(),2,n).unwrap())}
    pub fn bias(self,n:f32)->Self{unpack(k::g3_atlas_set(&self.raw(),3,n.to_bits()).unwrap())}
    pub fn normal_bias(self,n:f32)->Self{unpack(k::g3_atlas_set(&self.raw(),4,n.to_bits()).unwrap())}
    fn validate(&self,lamps:bool){
        match k::g3_atlas_validate(&self.raw(),lamps).unwrap(){
            0=>(),
            1=>panic!("A-local-shadows-tile: tile_size must be a power of two in 8..=2048"),
            2=>panic!("A-local-shadows-atlas: atlas_size must be a power of two in 8..=8192 and >= tile_size"),
            3=>panic!("A-local-shadows-max-tiles: max_tiles must be in 1..=64 and fit in (atlas_size / tile_size)^2"),
            4=>panic!("A-local-shadows-bias: bias and normal_bias must be finite and nonnegative"),
            5=>panic!("A-local-shadows-lamps: call lamps() or socket_lamps() before local_shadows()"),
            _=>unreachable!(),
        }
    }
}
