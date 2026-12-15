use exact_game_core::math::Vec2;
use exact_game_tiles::Layer;

fn main() {
    // tests/review.rs also measures the debug-only bounding rectangle fault.
    for (n, full) in [
        (128, false),
        (1024, false),
        (128, true),
        (0, false),
        (-17, false),
    ] {
        let v = n as f32;
        let (cells, chunks) =
            Layer::default().sweep_work(Vec2::ZERO, Vec2::ZERO, Vec2::splat(v), full);
        let op = if full { 5 } else { 4 };
        let bits = v.to_bits();
        println!("pub fn test_work_{op}_{bits}() -> bool:\n\tvar state: FixedArray[i32,67]=fixed_new()\n\tlet z: f32=0.0\n\tlet n=f32_from_bits({bits})");
        println!("\tif gt_replay_query(op: {op},flags: 0,x: z,y: z,h: z,dx: n,dy: n,limit: z,edit state: state.as_mut_slice())!=0: return false");
        println!("\treturn state[12]=={cells} and state[13]=={chunks}");
    }
}
