mod k {include!("abi/swift.rs");}
fn main() {
    for i in 0..8 {
        let mut data=vec![0;16384];
        let n=k::at_swift_header(i,&mut data).unwrap();
        assert!(n>0);
        std::fs::write(format!("header{i}"),&data[..n as usize]).unwrap();
    }
}
