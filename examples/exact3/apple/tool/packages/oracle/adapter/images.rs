        let target=super::bridge::write(|dst|super::bridge::ffi::at_packages_image(0,triple.as_bytes(),dst))?;
        if target[0]!=0 {return Err(String::from_utf8(target).unwrap());}
        let mut row=&target[1..];
        let arch=&triple[..super::bridge::take(&mut row).len()];
        let platform=std::str::from_utf8(super::bridge::take(&mut row)).unwrap();
        let minimum=std::str::from_utf8(super::bridge::take(&mut row)).unwrap();
