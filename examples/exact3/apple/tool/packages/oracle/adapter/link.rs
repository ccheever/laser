        let frameworks=self.input(4);
        for archive in super::frameworks::embed(frameworks.values(),bundle,triple,args)?{
            self.resources(&archive)?;
        }
        let mut paths=Vec::new();
        for v in frameworks.values() {
            super::bridge::field(&mut paths,&v.display().to_string());
        }
        let result=super::bridge::write(|dst|super::bridge::ffi::at_packages_link(&paths,dst))?;
        args.extend(super::bridge::strings(&result));
        let base=bundle.as_os_str().as_encoded_bytes();
        let mut request=u32::try_from(base.len()).unwrap().to_le_bytes().to_vec();
        request.extend(base);
        request.extend(self.input(5).0);
        let pairs=swiftpm(5,&request);
        let mut items=pairs.as_slice();
        while !items.is_empty(){
            let source=next_path(&mut items);
            let target=next_path(&mut items);
