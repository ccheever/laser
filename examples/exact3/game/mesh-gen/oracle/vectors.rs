use exact_game_mesh_gen::linear_rgba;
fn main(){
 println!("@export_abi\npub fn test_colour() -> bool:");
 for [r,g,b,a] in [[0.9,0.9,0.9,1.],[0.15,0.12,0.1,1.],[0.08,0.14,0.05,1.],[0.45,0.52,0.14,1.],[-1.,2.,0.5,f32::NAN]]{
 println!("\tif mg_rgba(r: f32_from_bits({}), g: f32_from_bits({}), b: f32_from_bits({}), a: f32_from_bits({}))!={}: return false",r.to_bits(),g.to_bits(),b.to_bits(),a.to_bits(),u32::from_le_bytes(linear_rgba(r,g,b,a)));
 }
 println!("\treturn true");
}
