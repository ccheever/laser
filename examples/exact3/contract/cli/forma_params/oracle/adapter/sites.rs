    let choices:Vec<_>=aliases.iter().cloned().collect();
    let mut packet=crate::fp::Packet::new(1);
    let keys=packet.strings(&choices);
    packet.put(0,keys);
    let via_token = |s: &str| {
        let same=token_role.is_some() && role(s)==token_role;
        match cli_k::cli_fp_via(s.as_bytes(),token.as_bytes(),&packet.0,same).unwrap() {
            -2=>None,
            -1=>Some(Value::Null),
            i=>Some(json!({"token":choices[i as usize]}))
        }
    };
