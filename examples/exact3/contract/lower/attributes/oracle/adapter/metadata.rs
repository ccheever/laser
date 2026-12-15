    pub(crate) fn from_file(file:&File)->Option<Self>{
        let routes=file.routes.as_ref()?;
        let header=Stream::attrs(&routes.fields);
        let mut rows=Vec::new();
        let mut fields=Vec::new();
        let mut offsets=Vec::new();
        for row in &routes.rows{
            let s=Stream::attrs(&row.fields);
            rows.extend(u32::try_from(s.data.len()).unwrap().to_le_bytes());
            rows.push(row.component.is_some() as u8 | (row.presentation.is_some() as u8)<<1);
            fields.extend(s.data);
            offsets.push(s.offsets);
        }
        let mut chosen=vec![0;1+2*routes.rows.len()];
        let n=cl_ffi::cl_routes_from_file(&header.data,&rows,&fields,&mut chosen).unwrap();
        if n==0{return None}
        let back=match chosen[0]{
            u32::MAX=>String::new(),
            at=>match &routes.fields[header.offsets.binary_search(&at).unwrap()].value{
                Expr::Str(s,_)=>s.clone(), _=>unreachable!()
            }
        };
        let scrolls=chosen[1..n as usize].chunks_exact(2).map(|p|{
            let i=p[0] as usize;
            let row=&routes.rows[i];
            (row.name.clone(),row.fields[offsets[i].binary_search(&p[1]).unwrap()].value.clone())
        }).collect();
        Some(Self{slot:routes.slot.clone(),back,scrolls})
    }
