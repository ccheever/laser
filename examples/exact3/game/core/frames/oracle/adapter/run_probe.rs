#[allow(dead_code, unused_imports)]
mod runs { include!(env!("RUN_ABI")); }
fn main() {
    let mut s = runs::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut prefix = [9;3];
    let mut row = [9;7];
    for pass in 0..3 {
        assert!(s.prepare(0, pass!=0, &mut prefix).unwrap());
        assert_eq!(prefix,if pass==0 {[0;3]} else {[0,86,1]});
        for i in 0..86u32 {
            let key = i.to_le_bytes();
            assert!(s.declare(0,true,7,9,&key,if pass==2 && i==85 {0} else {u64::MAX},&mut row).unwrap());
            assert_eq!(row[0],u64::from(i));
            assert_eq!(row[1],u64::from(i)+1);
            let reuse=u64::from(pass>0 && !(pass==2 && i==85));
            assert_eq!(&row[2..4], &[reuse,reuse]);
        }
        assert!(s.declare(0,true,7,9,&5u32.to_le_bytes(),u64::MAX,&mut row).unwrap());
        assert_eq!(row[0],5);
    }
    assert!(s.retire(0).unwrap());
}
