#[path="abi/driver.rs"]
mod k;
use std::fs;

fn main() {
    let (mut steps, mut shown) = (0, 0);
    for i in 0..21 {
        let data = fs::read(format!("../dense/dense-{i}.bin")).unwrap();
        steps += u32::from_le_bytes(data[12..16].try_into().unwrap());
        assert_eq!(k::gc_ordinary_trace(&data).unwrap(), 0, "layout {i}");
    }
    for i in 0..6 {
        let data = fs::read(format!("shown-{i}.bin")).unwrap();
        shown += (data.len() - 60) / 20;
        for dense in [false,true] {
            assert_eq!(k::gc_ordinary_publications(&data, dense, &mut vec![1;4800], &mut vec![0;8000]).unwrap(), 0, "shown {i} {dense}");
        }
    }
    for n in [12,1600] {
        let size = n * 9 + 240;
        for (case, expected) in [("changes",0),("skipped",7)] {
            let data = fs::read(format!("../interrupt/{case}-{n}.bin")).unwrap();
            let mut rows = vec![0;size];
            let mut held = vec![0;size];
            assert_eq!(k::gc_twin_interrupt(&data, &mut rows, &mut held).unwrap(), expected);
        }
    }
    let mut count = 0;
    for line in fs::read_to_string("../dense/dense.txt").unwrap().lines().filter(|s| s.starts_with("digest ")) {
        let mut words = line.split_whitespace().skip(1);
        let ticks = words.next().unwrap().parse().unwrap();
        let expected: u64 = words.next().unwrap().parse().unwrap();
        assert_eq!(k::gc_ordinary_digest(ticks).unwrap(), expected);
        count += 1;
    }
    assert_eq!(count, 6);
    assert_eq!((steps,shown), (1912,9092));
    println!("Native matched 1912 ordinary steps, 9092 Shown rows per form and 4 watch cases with 6 digests");
}
