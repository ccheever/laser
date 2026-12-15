include!("common.rs");
mod original {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"));
    pub fn feed_value(name: &str) -> Value {
        DuoData.query(name, &[]).unwrap()
    }
}
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    pub fn wire(name: &str) -> Vec<u8> {
        let mut bytes = vec![0; k::duo_loan(name.as_bytes()).unwrap() as usize];
        let n = k::duo_answer(name.as_bytes(), 0, &mut bytes).unwrap();
        assert!(n >= 0);
        bytes.truncate(n as u32 as usize);
        bytes
    }
    pub fn feed_value(name: &str) -> exact_data_seam::Value {
        exact_data_seam::Value::from_bytes(&wire(name)).unwrap()
    }
}
fn main() {
    compare(
        "feed",
        50,
        || original::feed_value(black_box("feed")),
        || port::feed_value(black_box("feed")),
    );

    compare(
        "wire",
        50,
        || original::feed_value(black_box("feed")).to_bytes(),
        || port::wire(black_box("feed")),
    );
}
