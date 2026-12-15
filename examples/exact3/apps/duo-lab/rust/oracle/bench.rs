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
        let mut bytes = vec![0; 131072];
        let n = k::duo_query(name.as_bytes(), 0, u32::MAX, 1664525, &mut bytes).unwrap();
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
