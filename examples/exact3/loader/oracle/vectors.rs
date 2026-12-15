use exact_loader::exls::*;
fn literal(s: &[u8]) -> String {
    format!("b\"{}\"", s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>())
}
fn main() {
    let source = include_str!(concat!(env!("LANE_ROOT"), "/rust/loader/src/exls.rs"));
    let abc = source.split("let d = sha256_bytes(b\"").nth(1).unwrap().split('"').next().unwrap();
    let mut random = 0x1240002u64;
    let mut samples = vec![abc.as_bytes().to_vec()];
    for n in [0, 1, 55, 56, 63, 64, 65, 119, 120, 128, 257] {
        samples.push((0..n).map(|_| {
            random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
            (random >> 48) as u8
        }).collect());
    }
    for (i,s) in samples.iter().enumerate() {
        let prefix = u64::from_le_bytes(sha256_prefix_8(s));
        println!("pub fn test_loader_digest_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!("\tlet s={}\n\tlet want={}",literal(s),literal(&sha256_bytes(s)));
        println!("\tvar dst: FixedArray[u8, 32]=fixed_new()");
        println!("\tif loader_sha256_bytes(data: s, edit dst: dst.as_mut_slice())!=32: return false");
        println!("\tfor j in 0..<32:\n\t\tif dst[j]!=want[j]: return false");
        println!("\treturn loader_sha256_prefix_8(s)=={prefix}\n");
    }
}
