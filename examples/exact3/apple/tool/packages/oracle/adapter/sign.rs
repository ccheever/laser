        let display=path.display().to_string();
        let bytes=super::bridge::validated(|dst|super::bridge::ffi::at_sign_frameworks(
            display.as_bytes(),identity.as_bytes(),hardened,dst));
        if bytes.is_empty(){
            return Err(super::bridge::text(|dst|super::bridge::ffi::at_packages_stage(2,display.as_bytes(),dst)));
        }
        let args=super::bridge::strings(&bytes);
