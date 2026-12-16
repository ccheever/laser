        use super::bridge;
        let mut data=u32::try_from(compiler_flags.len()).unwrap().to_le_bytes().to_vec();
        for v in [name,self.sdk,self.triple,&self.out.display().to_string()]{
            bridge::field(&mut data,v);
        }
        for v in compiler_flags.iter().chain(search) {bridge::field(&mut data,v);}
        for path in sources {bridge::field(&mut data,&path.display().to_string());}
        let command=bridge::strings(&bridge::validated(|dst|
            bridge::ffi::at_packages_compile(stable.into(),&data,dst)));
