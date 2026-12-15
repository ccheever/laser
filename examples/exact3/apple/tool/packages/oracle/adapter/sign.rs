        let display=path.display().to_string();
        let bytes=super::bridge::write(|dst|super::bridge::ffi::at_sign_frameworks(
            display.as_bytes(),identity.as_bytes(),hardened,dst));
        if bytes.is_empty(){
            return Err(format!("unexpected embedded code {}",path.display()));
        }
        let args=super::bridge::strings(&bytes);
