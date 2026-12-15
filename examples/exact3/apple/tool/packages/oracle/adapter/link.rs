        let mut paths=Vec::new();
        for v in self.frameworks.values() {
            super::bridge::field(&mut paths,&v.display().to_string());
        }
        let result=super::bridge::write(|dst|super::bridge::ffi::at_packages_link(&paths,dst));
        args.extend(super::bridge::strings(&result));
