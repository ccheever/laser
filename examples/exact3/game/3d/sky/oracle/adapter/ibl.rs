use g3_native as k;
fn error(code:u32)->Result<(),&'static str>{
    match code{
        0=>Ok(()),
        1=>Err("invalid EIBL header"),
        2=>Err("environment map dimensions must be W x (3W/4) with W in 32..=16384 and a multiple of 32"),
        3=>Err("environment map pixel byte count does not match width * height * 4"),
        4=>Err("environment map max_range must be finite and positive, yaw finite"),
        5=>Err("environment map SH coefficients must be finite"),
        _=>unreachable!()
    }
}
impl EnvironmentMap{
    pub fn from_bytes(b:&[u8])->Result<Self,&'static str>{
        let mut f=[0;33];
        error(k::g3_environment_map_from_bytes(b,&mut f).unwrap())?;
        let rgba=&b[f[31] as usize..][..f[32] as usize];
        Ok(Self{
            irradiance_sh:std::array::from_fn(|i|std::array::from_fn(|j|f32::from_bits(f[3*i+j]))),
            width:f[27],height:f[28],max_range:f32::from_bits(f[29]),yaw:f32::from_bits(f[30]),rgba:rgba.to_vec()
        })
    }
    fn fields(&self)->(k::G3EnvironmentMap,[u32;27]){
        let m=k::G3EnvironmentMap{irradiance_first:0,max_range:self.max_range.to_bits(),width:self.width,height:self.height,
            yaw:self.yaw.to_bits(),rgba_first:0,rgba_count:self.rgba.len().try_into().unwrap_or(u32::MAX)};
        (m,std::array::from_fn(|i|self.irradiance_sh.as_flattened()[i].to_bits()))
    }
    pub(crate) fn validate(&self)->Result<(),&'static str>{
        let (m,sh)=self.fields();
        error(k::g3_ibl_validate(&m,&sh).unwrap())
    }
}
