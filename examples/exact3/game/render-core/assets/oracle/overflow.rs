pub fn rollover() -> bool {
    use std::panic::{catch_unwind,AssertUnwindSafe};
    let mut stock=std::hint::black_box(u64::MAX);
    let mut actual=stock;
    let mut q=[LayerWrite::default()];
    let head=LayerWrite{width:1,height:1,..Default::default()};
    let answer=k::rc_assets_store(&mut q,0,&head,stock).unwrap();
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_|{}));
    let rust=catch_unwind(AssertUnwindSafe(||stock+=1));
    let adapter=catch_unwind(AssertUnwindSafe(||publish_epoch(&mut actual,answer.epoch)));
    std::panic::set_hook(hook);
    assert_eq!((stock,rust.is_err(),head),(actual,adapter.is_err(),q[0]));
    rust.is_err()
}
