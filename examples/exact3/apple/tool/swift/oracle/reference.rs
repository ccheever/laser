use exact_apple_tool::build::scene_catalogue;
fn main() {
    for mask in 0..32 {
        let on = |b| mask & b != 0;
        println!("{} {}", mask, scene_catalogue(on(1), on(2), on(4), on(8), on(16)));
    }
}
