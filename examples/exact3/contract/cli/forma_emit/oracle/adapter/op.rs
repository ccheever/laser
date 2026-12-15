fn mark_tags(request: &Value) -> [u32; 4] {
    ["marks", "source", "sources", "baseline"].map(|k| match request[k] {
        Value::Null => 0,
        Value::Array(_) => 1,
        _ => 2,
    })
}

fn operation(op: &Op) -> Vec<u8> {
    fn conditions(fields: &mut Vec<String>, pairs: &[(String, String)]) {
        for (axis, value) in pairs {
            fields.extend([axis.clone(), value.clone()]);
        }
    }
    let mut fields = Vec::new();
    let mut flags = 0;
    let tag = match op {
        Op::SetDial { name, value } => {
            fields.extend([name.clone(), value.clone()]);
            0
        }
        Op::SetToken {
            name,
            value,
            comment,
            when,
            ..
        } => {
            fields.extend([
                name.clone(),
                value.clone(),
                comment.clone().unwrap_or_default(),
            ]);
            flags = comment.is_some() as usize;
            conditions(&mut fields, when);
            1
        }
        Op::UnsetTokenWhen { name, when } => {
            fields.push(name.clone());
            conditions(&mut fields, when);
            2
        }
        Op::AddToken {
            name,
            kind,
            value,
            meta,
            whens,
            comment,
            before,
        } => {
            fields.extend([
                name.clone(),
                kind.clone().unwrap_or_default(),
                value.clone(),
                comment.clone().unwrap_or_default(),
                before.clone().unwrap_or_default(),
            ]);
            flags = kind.is_some() as usize
                + 2 * comment.is_some() as usize
                + 4 * before.is_some() as usize
                + 8 * meta.len();
            fields.extend(meta.iter().cloned());
            for (pairs, value, comment) in whens {
                fields.extend([
                    value.clone(),
                    comment.clone().unwrap_or_default(),
                    if comment.is_some() { "1" } else { "" }.into(),
                    crate::fe::width(pairs.len()),
                ]);
                conditions(&mut fields, pairs);
            }
            3
        }
        Op::RenameToken { from, to } => {
            fields.extend([from.clone(), to.clone()]);
            4
        }
        Op::RemoveToken { name } => {
            fields.push(name.clone());
            5
        }
        Op::SetParam {
            name, value, when, ..
        } => {
            fields.extend([name.clone(), value.clone()]);
            conditions(&mut fields, when);
            6
        }
        Op::UnsetParam { name, when, .. } => {
            fields.push(name.clone());
            conditions(&mut fields, when);
            7
        }
        Op::AddAxisValue {
            axis,
            value,
            before,
        } => {
            fields.extend([
                axis.clone(),
                value.clone(),
                before.clone().unwrap_or_default(),
            ]);
            flags = before.is_some() as usize;
            8
        }
        Op::RemoveAxisValue { axis, value } => {
            fields.extend([axis.clone(), value.clone()]);
            9
        }
        Op::AddAxis {
            name,
            values,
            under_dark,
        } => {
            fields.push(name.clone());
            fields.extend(values.iter().cloned());
            flags = *under_dark as usize;
            10
        }
        Op::Restore { .. } => 11,
    };
    crate::fe::packet(
        tag,
        flags,
        &fields.iter().map(String::as_str).collect::<Vec<_>>(),
    )
}

fn request_fields(req: &Value, design: Option<&str>) -> Vec<u8> {
    fn tag(value: &Value) -> u8 {
        match value {
            Value::Null => 0,
            Value::String(_) => 1,
            Value::Array(_) => 2,
            _ => 3,
        }
    }
    let kind = req["kind"].as_str().unwrap_or("");
    let fields = ["kind", "sources", "name", "source"].map(|k| tag(&req[k]));
    let flags = usize::from(!req["marks"].is_null())
        + 2 * usize::from(design.is_some())
        + 4 * usize::from(req["resolved"] == true);
    let files = req["sources"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let types: Vec<_> = files
        .iter()
        .take(256)
        .map(|f| [tag(&f["name"]), tag(&f["text"])])
        .collect();
    let mut strings = vec![kind, std::str::from_utf8(&fields).unwrap()];
    strings.extend(types.iter().map(|t| std::str::from_utf8(t).unwrap()));
    crate::fe::packet(flags, files.len(), &strings)
}
