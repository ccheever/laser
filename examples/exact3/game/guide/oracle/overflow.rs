fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for base in [0,1,u32::MAX-1,u32::MAX] {
        for phases in [&[][..],&[0],&[1],&[0,1,1],&[1,0,0]] {
            let mut visible=base;
            let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let began=phases.iter().any(|p|*p!=0);
                visible+=u32::from(began);
            }));
            let next=k::shelf_contacts(base,phases,cfg!(port_checked)).unwrap();
            assert_eq!(next.overflow,u32::from(result.is_err()));
            assert_eq!(next.touches,visible);
        }
    }
}
