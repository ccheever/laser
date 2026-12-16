        let (a,b)=(a.into(),b.into());
        let (mut left,mut right)=(vec![0;774],vec![0;774]);
        let n=crate::tools_k::ffi::gc_difference_at(a.as_bytes(),b.as_bytes(),&mut left,&mut right).unwrap();
        assert_ne!(n,u64::MAX);
        left.truncate(n as u32 as usize);
        right.truncate((n>>32) as usize);
        Difference {section,entity:None,field:Vec::new(),a:String::from_utf8(left).unwrap(),b:String::from_utf8(right).unwrap()}
