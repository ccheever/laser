use exact_game_post::*;
pub fn values() {
let v=Vignette::default();
emit(0,0,0,&[v.strength.to_bits(),v.radius.to_bits(),v.softness.to_bits(),u32::from_le_bytes(v.colour)]);
let v=Vignette::subtle();
emit(0,1,0,&[v.strength.to_bits(),v.radius.to_bits(),v.softness.to_bits(),u32::from_le_bytes(v.colour)]);
let v=Vignette::cinematic();
emit(0,2,0,&[v.strength.to_bits(),v.radius.to_bits(),v.softness.to_bits(),u32::from_le_bytes(v.colour)]);
let v=Grade::default();
emit(1,0,0,&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits(),v.lift.to_bits(),v.gain.to_bits()]);
let v=Grade::exposed(-14.7f32);
emit(1,1,(-14.7f32).to_bits(),&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits(),v.lift.to_bits(),v.gain.to_bits()]);
let v=Grade::daylight(-14.7f32);
emit(1,2,(-14.7f32).to_bits(),&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits(),v.lift.to_bits(),v.gain.to_bits()]);
let v=Grade::golden_hour(-14.7f32);
emit(1,3,(-14.7f32).to_bits(),&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits(),v.lift.to_bits(),v.gain.to_bits()]);
let v=Grade::twilight(-14.7f32);
emit(1,4,(-14.7f32).to_bits(),&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits(),v.lift.to_bits(),v.gain.to_bits()]);
let v=Grade::night(-14.7f32);
emit(1,5,(-14.7f32).to_bits(),&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits(),v.lift.to_bits(),v.gain.to_bits()]);
let v=ToneMap::default();
emit(2,0,0,&[v.curve as u32]);
let v=ToneMap::reinhard();
emit(2,1,0,&[v.curve as u32]);
let v=ToneMap::filmic();
emit(2,2,0,&[v.curve as u32]);
let v=Outline::default();
emit(3,0,0,&[v.width.to_bits(),u32::from_le_bytes(v.colour),v.threshold.to_bits()]);
let v=AerialPerspective::default();
emit(4,0,0,&[v.sun_dir_mie_g[0].to_bits(),v.sun_dir_mie_g[1].to_bits(),v.sun_dir_mie_g[2].to_bits(),v.sun_dir_mie_g[3].to_bits(),v.sun_colour_strength[0].to_bits(),v.sun_colour_strength[1].to_bits(),v.sun_colour_strength[2].to_bits(),v.sun_colour_strength[3].to_bits(),v.haze_colour_density[0].to_bits(),v.haze_colour_density[1].to_bits(),v.haze_colour_density[2].to_bits(),v.haze_colour_density[3].to_bits(),v.shadow_haze_falloff[0].to_bits(),v.shadow_haze_falloff[1].to_bits(),v.shadow_haze_falloff[2].to_bits(),v.shadow_haze_falloff[3].to_bits(),v.height_range[0].to_bits(),v.height_range[1].to_bits(),v.height_range[2].to_bits(),v.height_range[3].to_bits(),v.shafts[0].to_bits(),v.shafts[1].to_bits(),v.shafts[2].to_bits(),v.shafts[3].to_bits(),v.shaft_samples as u32]);
let v=AgX::default();
emit(5,0,0,&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits()]);
let v=AgX::punchy();
emit(5,1,0,&[v.exposure.to_bits(),v.contrast.to_bits(),v.saturation.to_bits()]);
let v=AmbientOcclusion::default();
emit(6,0,0,&[v.intensity.to_bits(),v.radius.to_bits(),v.bias.to_bits(),v.samples as u32]);
let v=AmbientOcclusion::low();
emit(6,1,0,&[v.intensity.to_bits(),v.radius.to_bits(),v.bias.to_bits(),v.samples as u32]);
let v=AmbientOcclusion::medium();
emit(6,2,0,&[v.intensity.to_bits(),v.radius.to_bits(),v.bias.to_bits(),v.samples as u32]);
let v=AmbientOcclusion::high();
emit(6,3,0,&[v.intensity.to_bits(),v.radius.to_bits(),v.bias.to_bits(),v.samples as u32]);
let v=Bloom::default();
emit(7,0,0,&[v.threshold.to_bits(),v.intensity.to_bits(),v.radius.to_bits()]);
let v=Bloom::subtle();
emit(7,1,0,&[v.threshold.to_bits(),v.intensity.to_bits(),v.radius.to_bits()]);
let v=Bloom::lanterns();
emit(7,2,0,&[v.threshold.to_bits(),v.intensity.to_bits(),v.radius.to_bits()]);
let v=ContactShadows::default();
emit(8,0,0,&[v.sun_direction[0].to_bits(),v.sun_direction[1].to_bits(),v.sun_direction[2].to_bits(),v.max_distance.to_bits(),v.thickness.to_bits(),v.strength.to_bits(),v.fade_start.to_bits(),v.fade_end.to_bits(),v.steps as u32]);
}
fn emit(effect:u32,preset:u32,exposure:u32,data:&[u32]){
    print!("values {effect} {preset} {exposure} {}",data.len());
    for j in 0..25 {print!(" {}", data.get(j).unwrap_or(&0))}
    println!();
}
