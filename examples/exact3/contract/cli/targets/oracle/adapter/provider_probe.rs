    let display = app.join("package.json").display().to_string();
    let mut history = vec![];
    let input = |history: &[Value]| provider_packet(interface, manifest, &dependencies, "<package.json>", history);
    let mut direct_match = false;
    let mut consult = |code: u32, specifier: &str| {
        let mut output = code.to_le_bytes().to_vec();
        crate::targets_trace::field(&mut output,specifier);
        crate::targets_trace::record("provider",&input(&history),&output);
        if code==1 {
            let declared = resolve::member_declares(app,specifier);
            history.push(Value::Bool(declared));
            (declared,None)
        } else {
            let result = installed(specifier);
            direct_match |= result.is_some();
            history.push(result.as_ref().map_or(Value::Null, |v| Value::String(v.identity.name.clone())));
            (false,result)
        }
    };
    let answer = (|| {
ORIGINAL
    })();
    let mut output = Vec::new();
    match &answer {
        None => output.extend(0u32.to_le_bytes()),
        Some(Ok(p)) => {
            if direct_match {
                output.extend(3u32.to_le_bytes());
            } else {
                output.extend(4u32.to_le_bytes());
                let index = interface.endorsed.iter().position(|v| v.file==p.file && v.digest==p.identity.digest).unwrap();
                output.extend((index as u32).to_le_bytes());
            }
            crate::targets_trace::field(&mut output,&p.identity.name);
        }
        Some(Err(message)) => {
            output.extend(5u32.to_le_bytes());
            crate::targets_trace::field(&mut output,&message.replace(&display,"<package.json>"));
        }
    }
    crate::targets_trace::record("provider",&input(&history),&output);
    answer
