fn storage_overlay(text: &mut String) {
    let enum_fields = bind_fields(text);
    let start = text.find("impl InheritedStyle {").unwrap();
    let end = text[start..].find("\n}\n").unwrap() + start + 2;
    let decl = text.find("pub struct InheritedStyle {").unwrap();
    let before = text[..decl].rfind("#[derive(Debug)]").unwrap();
    let mut children = String::new();
    let mut debug = String::new();
    let mut locals = String::new();
    let mut load = String::new();
    let mut publish = String::new();
    let mut copy = String::new();
    let mut loans = String::new();
    let mut index = 0;
    for line in text[start..end].lines().map(str::trim) {
        if let Some(tail) = line.strip_prefix("if mask.has(") {
            let (id, action) = tail.split_once(") ").unwrap();
            let assignment = action
                .strip_prefix("{ self.")
                .unwrap()
                .strip_suffix("; }")
                .unwrap();
            let (field, value) = assignment.split_once(" = ").unwrap();
            let prefix = format!("{field}: ");
            let ty = text[decl..start]
                .lines()
                .find_map(|s| s.trim().strip_prefix(&prefix))
                .unwrap()
                .trim_end_matches(',');
            let bits = format!("self.rows[{index}].bits");
            let rendered = if matches!(ty, "f32" | "u8" | "u16" | "u32") {
                format!("(f64::from_bits({bits}) as {ty})")
            } else if enum_fields.contains(id) {
                format!("{ty}::from_wire({bits} as u8).unwrap()")
            } else {
                children.push_str(&format!("{field}:{ty},\n"));
                locals.push_str(&format!("let mut slot_{field}=None;\n"));
                load.push_str(&format!("{id} => slot_{field}=Some({value}),\n"));
                publish.push_str(&format!("{field}:slot_{field}.unwrap(),\n"));
                copy.push_str(&format!("{id} => {action},\n"));
                loans.push_str(&format!(
                    "spans[{index}] = words.span(&self.{field});\n"
                ));
                format!("self.{field}")
            };
            debug.push_str(&format!("builder.field({field:?},&{rendered});\n"));
            index += 1;
        }
    }
    assert_eq!(index, 63);
    let inherited = include_str!("inherited.inc")
        .replace("/* children */", &children)
        .replace("/* debug */", &debug)
        .replace("/* locals */", &locals)
        .replace("/* load */", &load)
        .replace("/* publish */", &publish)
        .replace("/* copy */", &copy)
        .replace("/* loans */", &loans);
    text.replace_range(before..end, &inherited);
    text.push_str(include_str!("loans.inc"));

    let start = text.find("    pub fn validate_domain(").unwrap();
    let end = start + text[start..].find("\n    }").unwrap() + 6;
    text.replace_range(start..end, include_str!("domain.inc"));

    let start = text
        .find("        if mask.has(StyleId::Width) { out.")
        .unwrap();
    let end = text.find("        (out.mask, out.written)").unwrap();
    let mut arms = String::new();
    for line in text[start..end].lines().map(str::trim) {
        if line.contains("decode_grid_rows") {
            continue;
        }
        let (id, action) = line
            .strip_prefix("if mask.has(")
            .unwrap()
            .split_once(") ")
            .unwrap();
        arms.push_str(&format!("{id} => {action},\n"));
    }
    let decode = include_str!("decode.inc").replace("/* fields */", &arms);
    text.replace_range(start..end, &decode);

    let start = text.find("pub fn encode_overlaid(").unwrap();
    let end = text.find("    /// The first masked row").unwrap();
    let body = &text[start..end];
    let begin = body.find("match id {").unwrap();
    let stop = body[begin..].find("\n                }").unwrap() + begin + 18;
    let encode = include_str!("encode.inc").replace("/* fields */", &body[begin..stop]);
    text.replace_range(start..end, &encode);
    let original = "self.encode_overlaid(self.mask, self.written, self, w);";
    assert!(text.contains(original));
    *text = text.replace(
        original,
        "let mut steps=[0;256];
        let count=laser_style::ks_style_props_encode_patch(&self.mask.words,&mut steps).unwrap();
        self.k_write_steps(self.mask,self.written,self,w,&steps[..count as usize]);",
    );
}

// Generate only the transport arms from the schema. Numeric values
// cross as raw words. Optional payloads carry a separate presence bit.
fn bind_fields(text: &mut String) -> std::collections::BTreeSet<String> {
    let mut enum_fields = std::collections::BTreeSet::new();
    let start = text.find("    pub fn get(&self, id: StyleId)").unwrap();
    let end = start + text[start..].find("\n    }").unwrap() + 6;
    let mut args = String::new();
    let mut arms = String::new();
    for line in text[start..end]
        .lines()
        .map(str::trim)
        .filter(|s| s.starts_with("StyleId::"))
    {
        let (id, expr) = line.split_once(" => ").unwrap();
        if let Some(value) = expr.strip_prefix("RowValue::Number(") {
            let field = value.strip_suffix(" as f64),").unwrap();
            args.push_str(&format!("{id} => (StorageWord::raw({field}),true),\n"));
        } else if let Some((field, tail)) = expr.split_once(".map(") {
            if tail.starts_with("|n|") {
                args.push_str(&format!(
                    "{id} => ({field}.unwrap_or_default() as u32,{field}.is_some()),\n"
                ));
            } else {
                args.push_str(&format!("{id} => (0,{field}.is_some()),\n"));
                arms.push_str(&format!(
                    "{id} => RowValue::ColorValue({field}.unwrap()),\n"
                ));
            }
        } else {
            if let Some(value) = expr.strip_prefix("RowValue::Enum(") {
                let field = value.strip_suffix(".name()),").unwrap();
                enum_fields.insert(id.to_owned());
                args.push_str(&format!("{id} => ({field} as u32,true),\n"));
            }
            arms.push_str(&format!("{id} => {expr}\n"));
        }
    }
    text.replace_range(
        start..end,
        &include_str!("read.inc")
            .replace("/* input */", &args)
            .replace("/* typed */", &arms),
    );
    text.push_str(include_str!("words.inc"));

    let from = text
        .find("        let Some(value) = metric.as_ref()")
        .unwrap();
    let end = text[from..].find("        Ok(())").unwrap() + from;
    let mut calls = String::new();
    let mut action = 2;
    let region = &text[from..end];
    let begin = region.find("        match id {\n").unwrap() + "        match id {\n".len();
    let stop = region
        .find("\n        }\n        self.relative.put(")
        .unwrap();
    for line in region[begin..stop].lines() {
        if line.starts_with("            StyleId::") {
            let (_, body) = line.split_once(" => ").unwrap();
            calls.push_str(&format!("{action} => {body}\n"));
            action += 1;
        } else {
            calls.push_str(line);
            calls.push('\n');
        }
    }
    assert_eq!(action, 130);
    text.replace_range(
        from..end,
        &include_str!("dynamic.inc").replace("/* actions */", &calls),
    );
    enum_fields
}
