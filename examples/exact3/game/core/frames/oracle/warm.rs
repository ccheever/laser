// Provide the native ABI scratch loans. K creates, changes and retires
// every token and validates the edit descriptors before returning.
#[allow(dead_code)]
mod k { include!("warm_abi/whole.rs"); }
fn main() {
    for case in include_str!("warm.txt").lines() {
        let mut words=case.split_whitespace();
        let instance=words.next().unwrap()!="entity";
        let [n, changed, writes, probes]:[usize;4]=words.map(|s|s.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
        assert_eq!((writes,probes),(changed,n));
        assert!(k::gc_frames_whole(n as u32,changed as u32,instance,false,
            &mut vec![0;10*n],&mut vec![0;3*n],&mut vec![0;10*writes],
            &mut vec![0;n],&mut vec![0;8*n],&mut vec![0;n]).unwrap());
        println!("{case}");
    }
}
