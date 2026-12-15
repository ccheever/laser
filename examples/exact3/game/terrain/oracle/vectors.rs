use exact_game_terrain::RoadProfile;
fn main(){
 println!("@export_abi\npub fn test_curve() -> bool:\n\tvar r=tr_default()\n\tr.curve=3.5");
 let r=RoadProfile{road_curve:3.5,..RoadProfile::default()};
 for i in -8..=8 {let z=i as f32 * 5.; println!("\tif f32_to_bits(tr_center(r:, z: f32_from_bits({})))!={}: return false",z.to_bits(),r.center_x(z).to_bits());}
 println!("\treturn true");
}
