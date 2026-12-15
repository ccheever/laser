        let earlier:Vec<_>=a.rows.iter().take_while(|(key,_)|key!=k)
            .filter(|((s,st,_),_)|*s==k.0 && *st==k.1).map(|((..,r),_)|r).collect();
        let later=today.rows.iter().any(|((s,st,r),_)|*s==k.0 && *st==k.1 && *r!=k.2 && overlap(r,&k.2) && !earlier.contains(&r));
        let value=edit.before.as_ref().and_then(Lit::value);
        let shown=now.as_ref().map_or(Value::Null,|l|json!(l.text()));
        let code=crate::fe::cli_revert_plan(edit.order,now==edit.before,styles.contains(&k.0),now==edit.after,today.spread.contains(k),k.1.is_empty(),edit.before.is_some(),now.is_some(),value.is_some(),later).unwrap();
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
