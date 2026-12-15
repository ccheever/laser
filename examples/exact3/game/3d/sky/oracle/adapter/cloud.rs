fn cloud(c:&CloudShadow)->k::G3CloudShadow{
    k::G3CloudShadow{origin_x:c.origin_xz[0].to_bits(),origin_z:c.origin_xz[1].to_bits(),
        axis_x:c.storm_axis_xz[0].to_bits(),axis_z:c.storm_axis_xz[1].to_bits(),
        coverage:c.coverage.to_bits(),scale:c.scale.to_bits(),speed:c.speed.to_bits(),
        min_transmittance:c.min_transmittance.to_bits(),storm_split:c.storm_split.to_bits(),
        cloud_base_m:c.cloud_base_m.to_bits(),tick_hz:c.tick_hz.to_bits()}
}
impl Default for CloudShadow{
    fn default()->Self{
        let c=k::g3_cloud_default().unwrap();
        let f=f32::from_bits;
        Self{origin_xz:[f(c.origin_x),f(c.origin_z)],storm_axis_xz:[f(c.axis_x),f(c.axis_z)],
            coverage:f(c.coverage),scale:f(c.scale),speed:f(c.speed),min_transmittance:f(c.min_transmittance),
            storm_split:f(c.storm_split),cloud_base_m:f(c.cloud_base_m),tick_hz:f(c.tick_hz)}
    }
}
fn encode(c:&CloudShadow)->[u8;128]{
    let mut dst=[0;128];
    assert!(k::g3_cloud_shadow_packed(&cloud(c),&mut dst).unwrap());
    dst
}
impl CloudShadow{
    pub fn packed(&self)->[[f32;4];3]{
        let b=encode(self);
        std::array::from_fn(|i|std::array::from_fn(|j|f32::from_le_bytes(b[16*i+4*j..][..4].try_into().unwrap())))
    }
}
