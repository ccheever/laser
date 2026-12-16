impl Input {
    pub(super) fn read(&self)->(Vec<u32>,Vec<u8>) {
        let mut dst=vec![0;4+self.rows.len()];
        let mut css=vec![0;self.text.len()+256*(self.rows.len()/4)];
        let n=crate::ffi::cl_theme_document(1,&self.rows,&self.cells,&self.ranges,&self.kinds,
            &self.edges,&self.text,&mut dst,&mut css).unwrap();
        assert_ne!(n,NONE);
        dst.truncate(4+2*dst[3] as usize+4*n as usize);
        (dst,css)
    }
    pub(super) fn name(&self,id:u32)->String {
        let i=2*id as usize;
        String::from_utf8(self.text[self.ranges[i] as usize..self.ranges[i+1] as usize].to_vec()).unwrap()
    }
}

pub(super) fn sources(file:&File)->Vec<u32>{
    Input::project(Some(file),file.theme.as_ref()).read().0
}
