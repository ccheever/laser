use exact_game_physics_hulls::AddedHulls;
use exact_game_physics_3d::ConvexHull3D;
fn main(){
 println!("@export_abi\npub fn test_dimensions() -> bool:");
 for (r,h) in [(1.,2.),(0.,2.),(-1.,1.),(f32::NAN,1.),(1.,f32::INFINITY),(1.,0.)]{
 let result=ConvexHull3D::prism(r,h);
 println!("\tif hu_dimensions(radius: f32_from_bits({}), height: f32_from_bits({}))!={}: return false",r.to_bits(),h.to_bits(),result.is_err() as u32);}
 println!("\treturn true");
}
