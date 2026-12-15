use exact_game_core::Entity;
use exact_game_physics_kinematic::Pair;
fn entity(x:u64)->Entity {Entity{index:(x>>32) as u32,generation:x as u32}}
fn low(a:u64,b:u64)->u64 {
    let e=Pair::of(entity(a),entity(b)).low;
    (e.index as u64)<<32|e.generation as u64
}
fn main(){
    let mut seed=17u64;
    for (a,b) in [(0,1<<32),(2<<32,0),(1,0),(7,7),(u64::MAX,1<<32)]
        .into_iter().chain((0..16).map(|_|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(seed,seed.rotate_left(43))})) {
        println!("kin_pair_of(a: {a}, b: {b})=={}",low(a,b));
    }
}
