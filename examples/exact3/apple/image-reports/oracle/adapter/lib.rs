include!(env!("BINDINGS"));
use exact_apple_images::Target;
use std::ffi::c_void;
pub unsafe extern "C" fn exact_images_scrolled(
    raw: *mut c_void,
    session: u64,
    target: *const Target,
    offset: f64,
    maximum: f64,
    completed: bool,
) -> bool {
    let mut request = [0; 6];
    assert!(ffi::ir_scrolled(
        raw as u64,
        session,
        target as u64,
        offset.to_bits(),
        maximum.to_bits(),
        completed,
        &mut request
    )
    .unwrap());
    let [owner, id, t, x, m, end] = request;
    let result = exact_apple_images::scroll(
        owner as *mut c_void,
        id,
        t as *const Target,
        f64::from_bits(x),
        f64::from_bits(m),
        end != 0,
    );
    ffi::ir_return(result).unwrap()
}
