fn main() {
    for (tag, path) in std::env::args().skip(1).enumerate() {
        let mut bytes = vec![0; 65536];
        let n = surfaces::web_surfaces_asset(tag as u32, &mut bytes).unwrap();
        bytes.truncate(n.try_into().unwrap());
        std::fs::write(path, bytes).unwrap();
    }
    for tag in [0, 1, 2, 3, 4, 6, 7, 8, 9] {
        println!("{}", surfaces::web_surfaces_limit(tag).unwrap());
    }
}
