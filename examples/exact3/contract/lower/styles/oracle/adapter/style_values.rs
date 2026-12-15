pub fn style_values(name: &str, value: &Expr) -> Result<Vec<(StyleId, Expr)>, LowerError> {
    let (text, nodes, _) = crate::tags::project(value);
    let mut ids = [0; 256];
    let mut reply = 0;
    let mut parts = None;
    loop {
        let code =
            cl_ffi::cl_style_values(name.as_bytes(), &text, &nodes, reply, &mut ids).unwrap();
        crate::tags::record("style_values");
        if code >> 32 == 2 {
            parts = sides(name, value)?;
            reply = if parts.is_some() { 2 } else { 1 };
            continue;
        }
        let mut output = vec![];
        for (i, &id) in ids[..code as u32 as usize].iter().enumerate() {
            let v = match code >> 32 {
                1 => value.clone(),
                3 => component(value, name, i)?,
                4 => parts.as_ref().unwrap()[i].clone(),
                _ => unreachable!(),
            };
            output.push((StyleId::ALL[id as usize], v));
        }
        return Ok(output);
    }
}
