include!("constants.rs");

fn main() {
    for (tag, path) in std::env::args().skip(1).enumerate() {
        std::fs::write(path, asset(tag as u32)).unwrap();
    }
    for tag in [0, 1, 2, 3, 4, 6, 7, 8, 9] {
        println!("{}", limit(tag));
    }
}
