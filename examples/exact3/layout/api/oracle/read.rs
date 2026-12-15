use std::io::Read;

mod k {
    include!(env!("LA_BINDING"));
}

fn main() {
    let mut f = std::fs::File::open(std::env::args().nth(1).unwrap()).unwrap();
    let n = f.metadata().unwrap().len();
    assert!(n > 0 && n % 516 == 0);
    for i in 0..n / 516 {
        let mut bytes = [0; 516];
        f.read_exact(&mut bytes).unwrap();
        let data: [u32; 129] = std::array::from_fn(|j| {
            u32::from_le_bytes(bytes[j * 4..j * 4 + 4].try_into().unwrap())
        });
        let mut actual = [0xdeadbeef; 64];
        let count = k::la_probe(&data[..64], &mut actual).unwrap();
        assert_eq!(count, data[64], "case {i} input {:?}", &data[..64]);
        assert_eq!(actual, &data[65..], "case {i} input {:?}", &data[..64]);
    }
    println!("native matches Rust on {} cases", n / 516);
}
