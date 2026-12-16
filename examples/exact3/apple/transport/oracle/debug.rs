include!(env!("BINDINGS"));
fn main() {
    let mut seed = 4921u64;
    let mut bytes = [0u8; 32];
    let mut dst = [0u8; 129];
    let mut count = 0;
    for i in 0..1_000_000 {
        for chunk in bytes.chunks_mut(8) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            chunk.copy_from_slice(&seed.to_le_bytes());
        }
        let body=&bytes[..i%33];
        let expected=serde_json::to_vec(body).unwrap();
        let n=at_debug_body(body,&mut dst).unwrap() as usize;
        assert_eq!(&dst[..n],expected,"{i} {seed} {body:?}");
        count+=1;
    }
    println!("{count}");
}
