        let mut r = [0;18];
        let status = scene_k::ffi::scene_for_image(node,fit,extend,tint.as_ref().map_or(&[], |t| &t[..]),
            symbol_ink,rendering,palette.as_flattened(), &mut r).unwrap();
        if status==0 {return None;}
        assert_eq!(status,1);
        Some(Self::new(r[0],r[1],r[2],r[3],r[4],r[5],r[6],r[7],r[8],
                       r[9],r[10],r[11],r[12],r[13],r[14],r[15],r[16],r[17]))
    }
}
