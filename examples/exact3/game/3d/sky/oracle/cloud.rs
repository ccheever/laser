use exact_game_core::data::{find,Replaced};
include!("cloud_body.rs");
fn words(c:CloudShadow)->[u32;11]{
    [c.origin_xz[0],c.origin_xz[1],c.storm_axis_xz[0],c.storm_axis_xz[1],
    c.coverage,c.scale,c.speed,c.min_transmittance,c.storm_split,c.cloud_base_m,c.tick_hz].map(f32::to_bits)
}
fn main(){
    let mut out=vec![];
    let base=CloudShadow::default();
    for i in 0..96usize {
        let axis=[[0.,0.],[0.,1e-5],[-3.,4.],[2.,-1.],[0.,1.1e-5],[f32::NAN,0.],[1e-6,2e-6],[7.,-9.]][i%8];
        let seq=[-0.,1e-5,1e-4,0.48,1.,1.5,-1.,f32::NAN,20.,-5.,0.,1e-3];
        let c=if i==0{base}else{CloudShadow{
            origin_xz:[i as f32*0.7,-3.],storm_axis_xz:axis,
            coverage:seq[i%12],scale:seq[(i+1)%12],speed:seq[(i/3)%12],
            min_transmittance:seq[(i+5)%12],storm_split:seq[(i/8)%12],
            cloud_base_m:seq[(i+6)%12],tick_hz:seq[(i+7)%12]}};
        for w in words(c){out.extend(w.to_le_bytes())}
        out.extend(encode(&c));
        out.extend(u32::from(moving(&c)).to_le_bytes());
    }
    std::fs::write("cloud.bin",out).unwrap();
    let mut program=vec![];
    for slot in [0,17,u32::MAX]{
        let mut s="fn lit_shade(in: LitOut, front: bool, sun: f32) -> vec4f {\n}".to_owned();
        text(&mut s,slot);
        program.extend(slot.to_le_bytes());
        program.extend((s.len() as u32).to_le_bytes());
        program.extend(s.as_bytes());
    }
    std::fs::write("cloud_text.bin",program).unwrap();
    std::fs::write("cloud_source.bin",CLOUD_SHADOW_WGSL).unwrap();
}
