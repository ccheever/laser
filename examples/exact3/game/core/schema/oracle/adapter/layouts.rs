        fn names(shape: &Shape, result: &mut Vec<&'static str>) {
            match shape {
                Shape::Record(r) => {
                    result.push(r.name);
                    for f in &r.fields { names(&f.shape,result); }
                }
                Shape::Enum(e) => {
                    result.push(e.name);
                    for f in e.variants.iter().flat_map(|v| &v.fields) { names(&f.shape,result); }
                }
                Shape::Seq(s,_)|Shape::Array(s,_)|Shape::Option(s) => names(s,result),
                _ => {}
            }
        }
        let mut shapes = vec![args];
        shapes.extend(self.saved.iter().filter_map(|&i|
            (self.columns[i].kind)(self.registration.page_rows).shape()));
        shapes.extend(self.resources.iter().map(|r| (r.shape)()));
        let mut bytes=Writer::new();
        for shape in &shapes { shape.encode(&mut bytes); }
        #[cfg(debug_assertions)]
        let seeded=self.registration.one_map_identity;
        #[cfg(not(debug_assertions))]
        let seeded=false;
        let src=bytes.as_bytes();
        let s=crate::gc::gc_schema_check_layouts(src,seeded,&mut vec![0;src.len()*3]).unwrap();
        if s.code==0 { return Ok(()); }
        assert_eq!(s.code,4);
        let mut labels=Vec::new();
        for shape in &shapes { names(shape,&mut labels); }
        Err(SimError::DuplicateId {name: labels[s.first as usize],other: labels[s.second as usize]})
