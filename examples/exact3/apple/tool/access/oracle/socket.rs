// Both functions come from the pinned test. The second takes the PID as input.
fn main() {
    let mut seed = 71023u32;
    for fixture in ["products", "product", "images", "", "タブ", "a-b"] {
        assert_eq!(socket_path(fixture), with_pid(fixture, std::process::id()));
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for pid in [0, 9, 10, seed, u32::MAX] {
            let path = with_pid(fixture, pid);
            println!("{}", serde_json::json!([fixture, pid, path.file_name().unwrap().to_str().unwrap()]));
        }
    }
}
