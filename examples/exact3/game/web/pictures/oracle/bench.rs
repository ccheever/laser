fn main() {
    let mut s = exact_game_web::Session::new(1, 0);
    let start = std::time::Instant::now();
    let mut count = 0;
    for _ in 0..20000 {
        count += exact_game_web_pictures::absent(std::hint::black_box(&mut s));
    }
    println!("{} {}", start.elapsed().as_nanos(), count);
}
