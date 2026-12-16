        let mut p=0;
        loop{
            let span=crate::ffi::t262_specifier(text.as_bytes(),p).unwrap();
            if span==u64::MAX{break;}
            let end=span as u32;
            if let Some(f)=resolve(&file,&text[(span>>32) as usize..end as usize]){named.push(f);}
            if end as usize==text.len(){break;}
            p=end+1;
        }
        for next in named {
            let mut seen=vec![];
            let mut ends=vec![];
            for f in &found{
                seen.extend_from_slice(f.as_bytes());
                ends.push(seen.len() as u32);
            }
            if !crate::ffi::t262_fixture_name(path.as_bytes(),text.as_bytes(),next.as_bytes(),&seen,&ends).unwrap(){continue;}
