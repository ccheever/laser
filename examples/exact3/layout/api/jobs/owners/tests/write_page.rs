include!(env!("JOB_BINDING"));
fn main() {
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut page = host::Session::new(1).unwrap();
    page.create(0).unwrap();
    let mut seed = 0x73ab_5a18_b6de_407fu64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut original = Vec::new();
    for i in 0..count {
        let row = [next(), next(), next()];
        assert_eq!(page.la_jobs_store_transfer(0, original.len() as u32, &row).unwrap(), 1);
        original.push(row);
        if original.len() == 4096 || i+1 == count {
            let start = next() as usize % original.len();
            for j in 0..original.len() {
                let at = (start + j) % original.len();
                let mut got = [0; 3];
                assert_eq!(page.la_jobs_load_transfer(0, at as u32, true, &mut got).unwrap(), 1);
                assert_eq!(got, original[at]);
            }
            original.clear();
        }
    }
    println!("{count}");
}
