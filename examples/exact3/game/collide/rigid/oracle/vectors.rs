use exact_game_rigid_source::Cells;
fn main() {
    let (lo, hi) = (i32::MIN, i32::MAX);
    let mut ranges = vec![
        [-3,lo,4,hi], [0,0,4,2], [7;4], [0,0,-1,-1], [2,0,5,3],
        [0,2,3,6], [3,5,3,9], [8,1,8,1], [hi;4], [0,0,1,1],
        [1,1,2,2], [lo,lo,hi,hi], [lo,lo,hi,0],[0,0,8190,0],[0,0,8191,0],
    ];
    let mut seed=0x91d173efu32;
    for _ in 0..32 {
        ranges.push(std::array::from_fn(|_| {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i32
        }));
    }
    for [x,y,u,v] in ranges {
        let r=Cells{first:[x,y],last:[u,v]};
        println!("rg_count(x: {x}, y: {y}, u: {u}, v: {v})=={}",r.count() as u64);
    }
}
