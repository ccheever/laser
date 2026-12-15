    pub(crate) fn with_style_defaults(&self,tag:&str,parent:Option<&str>,existing:&[Attr])->Vec<Attr>{
        use crate::attribute_projection::Stream;
        let mut frames=Stream::new();
        let rows:Vec<_>=self.inherited_styles.iter().flatten().collect();
        for row in &rows{frames.push(&row.name,&row.value)}
        let mut chosen=[0;11];
        let n=cl_ffi::cl_with_style_defaults(tag.as_bytes(),parent.unwrap_or("").as_bytes(),&Stream::attrs(existing).data,&frames.data,&mut chosen).unwrap();
        chosen[..n as usize].iter().map(|&i|{
            let mut item=rows[i as usize].clone();
            item.written=false;
            item
        }).collect()
    }
