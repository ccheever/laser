fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for tick in [0,1,2,599,600,u64::MAX-1,u64::MAX] {
        for panic_at in [0,1,2,3,600,601,u64::MAX] {
            let result=std::panic::catch_unwind(||panic_at!=0 && tick+1==panic_at);
            let expected=result.map(u32::from).unwrap_or(2);
            assert_eq!(k::sound_gate(tick,panic_at,cfg!(port_checked)).unwrap(),expected);
        }
    }
}
