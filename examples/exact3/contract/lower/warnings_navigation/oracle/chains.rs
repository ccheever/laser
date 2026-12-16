// Link the same optimized K artifact used in the overlay. Rust's vectors
// and K's loans are ready before the timer starts.
#[path = "abi/nav.rs"]
mod nav;
fn bytes(hex: &str) -> Vec<u8> {
    hex.as_bytes().chunks_exact(2).map(|p| {
        u8::from_str_radix(std::str::from_utf8(p).unwrap(),16).unwrap()
    }).collect()
}
fn words(hex: &str) -> Vec<u32> {
    bytes(hex).chunks_exact(4).map(|p| u32::from_le_bytes(p.try_into().unwrap())).collect()
}
fn main() {
    for line in std::fs::read_to_string("chains.log").unwrap().lines() {
        let cells: Vec<_> = line.split('\t').collect();
        assert_eq!(cells[0], "7");
        let w=words(cells[1]);
        let t=bytes(cells[2]);
        let rows=words(cells[3]);
        let data=bytes(cells[4]);
        assert!(data.starts_with(b"lower-resource-launch-identity"));
        let mut d=vec![0;data.len()];
        let mut r=vec![0;rows.len()];
        let before=std::time::Instant::now();
        let n=nav::cl_warnings_navigation(&w,&t,7,&mut d,&mut r).unwrap();
        let elapsed=before.elapsed().as_nanos();
        assert_eq!(n as usize*9,rows.len());
        assert_eq!(rows,r);
        assert_eq!(data,d);
        let derives=w.chunks_exact(12).filter(|row| row[0]==51).count();
        println!("{derives} {elapsed}");
    }
}
