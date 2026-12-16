        let mut text=[0;10];
        let mut key=None;
        let mut n=snapshot_abi::builder::ce_snapshot_row_key(key_code.len,index as u32,false,false,&mut text).unwrap();
        if n== -3 {
            let frames=self.sites.frame(frames,1,region_id.0,index,Some(item.clone()),Some((String::new(),Value::Unit)),0,0)?;
            key=self.eval.eval_in(self.plan,key_code,frames).ok();
            n=snapshot_abi::builder::ce_snapshot_row_key(key_code.len,index as u32,true,key.is_some(),&mut text).unwrap();
        }
        if n==0 {
            let value=key.unwrap();
            let mut name=String::new();
            exact_core_plan::untyped(&value,&mut name);
            Ok((name,value))
        } else {
            Ok((String::from_utf8(text[..n as usize].to_vec()).unwrap(),Value::Number(index as f64)))
        }
    }
