pub(crate) fn pump(modules:bool,js:bool,views:bool,out:&mut String){
    let flags=modules as u8 | ((js as u8)<<1) | ((views as u8)<<2);
    out.push_str(&super::bridge::text(|dst|super::bridge::ffi::at_packages_pump(flags,dst)));
}
