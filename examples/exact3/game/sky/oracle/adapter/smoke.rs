use exact_game_sky::*;
fn main(){
    let mut x=VolumetricVortex::default();
    assert!(x.validate().is_ok());
    x.origin_base_r[3]=0.;
    assert_eq!(x.validate().unwrap_err(),"VolumetricVortex base_radius_m must be positive");
}
