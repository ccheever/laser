        let query=Lit::Other(String::new());
        let (data,table)=history_pack(a.rows.iter().chain(&today.rows)
            .map(|(key,value,multi)|(key,value,*multi)).chain(std::iter::once((k,&query,false))));
        let mut answer=[0;3];
        assert_eq!(crate::fe::cli_history_context(&data,&table,a.rows.len().try_into().unwrap(),&mut answer),Ok(3));
        let now=(answer[0]!=u32::MAX).then(||today.rows[answer[0] as usize].1.clone());
        let later=answer[1]!=0;
        let refuse=|why:&str,now:Value|json!({"file":file,"edit":e,"now":now,"why":why});
        let value=edit.before.as_ref().and_then(Lit::value);
        let shown=now.as_ref().map_or(Value::Null,|l|json!(l.text()));
        let code=crate::fe::cli_revert_plan(edit.order,now==edit.before,styles[style_start+source]!=u32::MAX,now==edit.after,answer[2]!=0,k.1.is_empty(),edit.before.is_some(),now.is_some(),value.is_some(),later).unwrap();
        match code {
            0=>already.push(json!({"file":file,"edit":e})),
            1=>conflicts.push(refuse("an order of border rows is not what set-state or set-row writes: put them back by hand",Value::Null)),
            2=>conflicts.push(refuse(&format!("no `style {}` in the file now",k.0),Value::Null)),
            3=>conflicts.push(refuse("the row has moved on since",shown)),
            4=>conflicts.push(refuse("the row is written over more than one line: edit it by hand",shown)),
            5=>conflicts.push(refuse("the commit added the style's row; set-row takes none away: remove it by hand",shown)),
            6=>conflicts.push(refuse("the commit removed the style's row; set-row adds none: put it back by hand",shown)),
            7=>conflicts.push(refuse("its value before is no string or number, which set-state and set-row write",shown)),
            8=>conflicts.push(refuse("put back last, it would paint over the block's other border rows: restore it by hand",shown)),
            9=>ops.push(json!({"op":"set-row","style":k.0,"row":k.2,"value":value,"file":file})),
            10=>ops.push(json!({"op":"set-state","style":k.0,"state":k.1,"row":k.2,"value":value,"file":file})),
            11=>unsets.push((k.clone(),e,shown)),
            _=>panic!("invalid K revert code"),
        }
    }
