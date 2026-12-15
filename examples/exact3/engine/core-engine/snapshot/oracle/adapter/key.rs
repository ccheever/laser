        let mut text=[0;10];
        let mut key=None;
        let mut n=snapshot_abi::builder::ce_snapshot_row_key(key_code.len,index as u32,false,false,&mut text).unwrap();
        if n== -3 {
            frames.push(Rc::new(DevFrame::Row {
                region:region_id.0,item:item.clone(),index,key:String::new(),
                key_value:Value::Unit,slots:HashMap::new()
            }));
            key=self.eval.eval_in(self.plan,key_code,frames).ok();
            frames.pop();
            n=snapshot_abi::builder::ce_snapshot_row_key(key_code.len,index as u32,true,key.is_some(),&mut text).unwrap();
        }
        if n==0 {
            let value=key.unwrap();
            let mut name=String::new();
            exact_core_plan::untyped(&value,&mut name);
            (name,value)
        } else {
            (String::from_utf8(text[..n as usize].to_vec()).unwrap(),Value::Number(index as f64))
        }
    }

