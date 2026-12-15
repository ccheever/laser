        let mut msg = vec![0; decl.name.len()+decl.shape.len()+256];
        let status = cl_ffi::ct_collections_shape(
            &[0, 1, u32::try_from(width).unwrap(), 1, 0, 0, 0, 0],
            decl.name.as_bytes(), decl.shape.as_bytes(), b"", b"", &mut msg,
        ).unwrap();
        if status >> 32 == 2 {
            return err("type-collection-width",
                String::from_utf8(msg[..status as u32 as usize].to_vec()).unwrap(), decl.shape_span);
        }
        assert_eq!(status, 0);
