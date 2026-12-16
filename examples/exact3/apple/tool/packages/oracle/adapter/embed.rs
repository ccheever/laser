        let mut ids=vec![];
        for entry in &dynamic {super::bridge::field(&mut ids,&entry.id);}
        for framework in &dynamic {
            let mut deps=vec![];
            for requirement in &framework.dependencies {super::bridge::field(&mut deps,requirement);}
            let missing=super::bridge::ffi::at_packages_embed(&ids,&deps).unwrap();
            if missing!=0 {
                let required=&framework.dependencies[usize::try_from(missing).unwrap()-1];
                return Err(format!("{} requires {required}. Supply the selected platform framework next to it.",framework.path.display()));
            }
            framework.stage(&root)?;
        }
        args.extend(super::bridge::strings(&super::bridge::write(|dst|
            super::bridge::ffi::at_packages_image(3,triple.as_bytes(),dst))));
