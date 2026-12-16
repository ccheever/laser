            let mode=separate as u8 | ((!self.legacy.is_empty() as u8)<<1);
            sources.extend(self.legacy.iter().cloned());
            registry.push_str(&super::bridge::text(|dst|
                super::bridge::ffi::at_packages_attach(mode,self.bindings.as_bytes(),dst)));
