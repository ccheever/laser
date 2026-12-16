include!(env!("TINY_ABI"));
pub extern "C" fn painter_steps(rows:u32)->u32 {
    let steps=ffi::painter_steps(rows).unwrap();
    assert_ne!(steps,0);
    steps
}
