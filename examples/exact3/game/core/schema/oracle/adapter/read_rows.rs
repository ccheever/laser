        let (entry,shape) = self.saved_column(id)?;
        let layout=(entry.kind)(64);
        let mut header=Writer::new();
        shape.encode(&mut header);
        let mut caps=Vec::new();
        capacities(&shape,&mut caps);
        let mut scratch=vec![0;bytes.len()];
        let r=crate::gc::gc_registration_read_rows(header.as_bytes(),&caps,n,bytes,true,
            layout.page_bytes(), layout.schema_page_offset(),
            &mut vec![0;8*caps.len()],&mut scratch).unwrap();
        let at=r.at as usize;
        Some(match r.code {
            0 => {
                to.raw(&scratch[..r.written as usize]);
                Ok(r.written as usize)
            },
            1 => Err(DecodeError::End{at}),
            2 => Err(DecodeError::Invalid{at, what: match r.why {
                1 => "a bool",
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                4 => "UTF-8",
                5 => "the end of the value",
                6 => "a growing list whose items encode to at least one byte",
                7 => "no row",
                9 => "table row count exceeds remaining input bytes",
                10 => "table allocation exceeds remaining input budget",
                _ => panic!("bad static shape")
            }}),
            5 => Err(DecodeError::UnknownVariant{ty:r.ty,tag:r.tag}),
            6 => Err(DecodeError::TooLong{capacity:r.ty as usize,len:r.tag as usize}),
            _ => panic!("row transport rejected {}",r.code),
        })
