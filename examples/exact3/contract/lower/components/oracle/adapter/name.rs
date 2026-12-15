    pub(crate) fn def_name(self, base: &str) -> String {
        let mut bytes=vec![0;base.len()+9];
        let key=2*u32::from(self.popover_child)+u32::from(self.a11y_merged);
        let len=cl_ffi::ffi::cl_components_def_name(base.as_bytes(),key,&mut bytes).unwrap();
        assert!(len as usize<=bytes.len());
        bytes.truncate(len as usize);
        String::from_utf8(bytes).unwrap()
    }
