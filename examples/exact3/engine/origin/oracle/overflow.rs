#[allow(dead_code)]
mod k { include!(env!("EO_ABI")); }
include!(env!("EO_FIELD"));
include!("adapter/overflow.rs");

fn outcome(f: impl FnOnce()->u32 + std::panic::UnwindSafe)->Result<u32,String> {
    std::panic::catch_unwind(f).map_err(|e| e.downcast_ref::<&str>().unwrap().to_string())
}
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    for place in [0,u32::MAX-1,u32::MAX] {
        let expected=outcome(||field_number(std::hint::black_box(place)));
        let scalar=outcome(||{
            let value=k::eo_field_number(place).unwrap();
            if value==0 {signal_overflow()}
            value
        });
        let write=outcome(||{
            let mut dst=[0;1];
            let status=k::eo_write(3,&[place],&mut dst).unwrap();
            if status>>31!=0 {signal_overflow()}
            dst[0]
        });
        assert_eq!(expected,scalar);
        assert_eq!(expected,write);
        if place==u32::MAX {println!("{}",if expected.is_err(){"panic"}else{"wrap"})}
    }
}
