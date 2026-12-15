    fn text(s:&str,mode:u32)->String{
        let mut dst=vec![0;s.len()+32];
        let n=st_k::st_fault_text(s.as_bytes(),mode,&mut dst).unwrap();
        dst.truncate(usize::try_from(n).unwrap());
        String::from_utf8(dst).unwrap()
    }
    pub(crate) fn nearest(mut self,nearest:Option<String>)->Fault{
        self.fix=Self::text(nearest.as_deref().unwrap_or(&self.fix),u32::from(nearest.is_some()));
        self.nearest=nearest;
        self
    }
}
