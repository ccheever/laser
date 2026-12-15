// Exercise the Rust error-return boundary against the stock probe's
// observed anchor words. The index keeps both keys on either error.
extern crate alloc;
include!("adapter/index.rs");

fn main() {
    let mut index = SizeIndex::new(f64::MAX).unwrap();
    index.replace_keys(vec![Rc::from("one")], None).unwrap();
    let token = index.measurement_token_at(0).unwrap();
    assert!(index.set_measured_height_at(0, token, 1.).unwrap());
    let mut splice = word(1);
    splice[1] = 1;
    index.send(9, b"two", &[3, u32::MAX], splice).unwrap();
    let original = index.capture_anchor(0.5, 1., false).unwrap();
    let mut cases = 0;
    for line in include_str!("vectors.tsv").lines() {
        if !line.starts_with("trace\trefused_splice\t4\t") {
            continue;
        }
        let row: Vec<_> = line.split('\t').collect();
        if row[6] == "0" {
            continue;
        }
        let mut anchor = original.clone();
        let data: Vec<u8> = row[3].as_bytes().chunks_exact(2)
            .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        let mut start = 0;
        let keys = row[4].split(',').map(|s| {
            let end = s.parse().unwrap();
            let key = Rc::from(core::str::from_utf8(&data[start..end]).unwrap());
            start = end;
            key
        }).collect();
        let before = work::entries();
        let err = index.replace_keys(keys, Some(&mut anchor)).unwrap_err();
        let mut observed = anchor.0[..6].to_vec();
        observed.push(work::entries() - before);
        let expected: Vec<u64> = row[7].split(',').map(|v| v.parse().unwrap()).collect();
        assert_eq!(observed, expected);
        match (row[6], err) {
            ("5", IndexError::ExtentOverflow) => (),
            ("3", IndexError::DuplicateKey(key)) => assert_eq!(key, "two"),
            pair => panic!("{pair:?}"),
        }
        assert_eq!(index.key(0), Some("one"));
        assert_eq!(index.key(1), Some("two"));
        cases += 1;
    }
    assert!(cases > 0);
    println!("{cases} refused replacements matched");
}
