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
    pub fn feed_value(name: &str) -> exact_data_seam::Value {
        let mut bytes = vec![0; k::duo_loan(name.as_bytes()).unwrap() as usize];
        let n = k::duo_answer(name.as_bytes(), 0, &mut bytes).unwrap();
        assert!(n >= 0);
        exact_data_seam::Value::from_bytes(&bytes[..n as u32 as usize]).unwrap()
    }
}
fn main() {
    compare(
        "feed",
        50,
        || original::feed_value(black_box("feed")),
        || port::feed_value(black_box("feed")),
    );
}
