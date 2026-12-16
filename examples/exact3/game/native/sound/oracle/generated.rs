#[test]
fn generated_headers() {
    let mut bytes=[0u8;128];
    let mut state=9191u32;
    for i in 0..1_000_000 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let n=if i%3==0{state}else{state%97};
        let len=((state>>11)%129) as usize;
        bytes[28..32].copy_from_slice(&n.to_le_bytes());
        bytes[i%28]=(state>>24) as u8;
        let src=&bytes[..len];
        assert_eq!(crate::k::ns_commands(src).unwrap(),crate::handoff::commands(src),"{i} {src:?}");
    }
}
