use exact_game_3d::Lighting;
fn main(){
    let mut data=vec![];
    for l in [Lighting::day(),Lighting::golden_hour(),Lighting::overcast(),Lighting::twilight(),Lighting::night()]{
        let s=&l.sun;
        let f=&l.fill;
        let e=&l.environment;
        let a=&l.atmosphere;
        let mut v=vec![s.direction.x,s.direction.y,s.direction.z];
        v.extend(s.colour);v.extend([s.illuminance,f32::from_bits(s.shadows as u32)]);
        v.extend([f.direction.x,f.direction.y,f.direction.z]);v.extend(f.colour);v.push(f.illuminance);
        v.extend(e.zenith);v.extend(e.horizon);v.extend(e.ground);
        v.extend([e.sun_disc,e.ambient,e.fog.density,e.fog.falloff,e.fog.base]);
        v.extend(a.wind);v.extend(a.dusk_colour);v.push(a.dusk_strength);
        v.extend(a.linear_fog);v.push(a.tick_hz);v.extend(a.rim_colour);v.push(a.rim_strength);
        v.extend(a.clouds);v.push(l.exposure);
        for x in v {data.extend(x.to_le_bytes())}
        for toggle in [false,true] {
            data.extend(u32::from(l.clone().shadows(toggle).sun.shadows).to_le_bytes());
        }
    }
    std::fs::write("lighting.bin",data).unwrap();
}
