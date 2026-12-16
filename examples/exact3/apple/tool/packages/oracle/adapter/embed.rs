        stage_images(&root,&dynamic)?;
        args.extend(super::bridge::strings(&super::bridge::validated(|dst|
            super::bridge::ffi::at_packages_image(3,triple.as_bytes(),dst))));
