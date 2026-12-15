            let measured=st_k::st_listed_path(t.path.as_bytes()).unwrap();
            let size=u32::try_from(measured & u64::from(u32::MAX)).unwrap();
            *read+=u64::from(size);
            let past=(measured>>32!=0).then(||((size-2) as usize,"::"));
