fn main() {
    let mut g=Seed(0x12345678);
    for i in 0..4096 {
        let a=g.bytes(i%257);
        let b=if i%2==0 {a[..i%(a.len()+1)].to_vec()} else {g.bytes(i%17)};
        assert_eq!(base_compare(&a,&b).unwrap(),a.cmp(&b) as i32);
    }
    println!("4096 comparisons");
    let a=g.bytes(256);
    let mut b=a.clone();
    b[255]^=1;
    bench("compare256",50000,||base_compare(bb(&a),bb(&b)).unwrap(),||bb(&a).cmp(bb(&b)) as i32);
}
