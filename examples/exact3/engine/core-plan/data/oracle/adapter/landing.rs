        let Value::Record(fields) = source else { return None };
        let reply = fields.first();
        let held = fields.get(2);
        let resource = fields.get(3);
        if !ffi::cp_data_landing(true, fields.len() as u32,
            matches!(reply, Some(Value::List(_))), matches!(held, Some(Value::List(_))),
            matches!(resource, Some(Value::Number(_)))).unwrap() {
            return None;
        }
        let (Some(Value::List(reply)), Some(Value::List(held)), Some(Value::Number(resource))) =
            (reply, held, resource) else { unreachable!() };
        Some(Landing { reply, held, resource: *resource })
