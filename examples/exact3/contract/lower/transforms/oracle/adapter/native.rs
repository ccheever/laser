/// Whether this name belongs to an app module.
pub fn is_module_tag(name:&str)->bool {
    let v=cl_ffi::cl_is_module_tag(name.as_bytes()).unwrap();
    static ONCE:std::sync::Once=std::sync::Once::new();
    ONCE.call_once(||{
        if let Ok(p)=std::env::var("TRANSFORMS_TRACE") {
            std::fs::write(p,"cl_is_module_tag\n").unwrap();
        }
    });
    v
}
