            let mut data=Vec::new();
            let mut ends=Vec::new();
            for e in &all {
                if let Some(path)=&e.file {data.extend_from_slice(path.as_os_str().as_encoded_bytes());}
                ends.push(u32::try_from(data.len()).unwrap());
            }
            let mut ids=vec![0;ends.len()];
            let n=crate::fs_ffi::cli_fs_refusals(&data,&ends,&mut ids).unwrap();
            if n== -2 {
                let e=&all[0];
                Err(format!("the design's build stopped first: [{}] {}",e.id,e.message))
            }else{
                Ok(ids[..usize::try_from(n).unwrap()].iter().map(|&i|{
                    let e=&all[i as usize];
                    (None,e.span.line,e.span.col,e.id.clone(),e.message.clone())
                }).collect())
            }
