fn places() {
    let mut seed = 0xcafe_1234u32;
    for (n, file) in ["", "app.contract", "α/🐈", "a:b"].iter().cycle().take(20).enumerate() {
        let line = match n { 0 => 0, 1 => 1, 2 => u32::MAX, _ => seed };
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let col = if n == 2 { u32::MAX } else { seed };
        let place = Place { file: file.to_string(), line, col };
        println!("place\t{file}\t{line}\t{col}\t{place}");
    }
}
