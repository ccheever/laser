// Adapt only forwarded.rs. Keep the public struct and its typed fields,
// including the original Debug implementation.
fn storage_overlay(text: &mut String) {
    let start = text.find("impl InheritedStyle {").unwrap();
    let end = text[start..].find("\n}\n").unwrap() + start + 2;
    let mut locals = String::new();
    let mut load = String::new();
    let mut publish = String::new();
    let mut copy = String::new();
    let mut compare = String::new();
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
            locals.push_str(&format!("let mut slot_{field}=None;\n"));
            load.push_str(&format!("{id} => slot_{field}=Some({value}),\n"));
            publish.push_str(&format!("{field}:slot_{field}.unwrap(),\n"));
            copy.push_str(&format!("{id} => {action},\n"));
            compare.push_str(&format!(
                "diff |= u64::from(self.{field} != other.{field}) << {index};\n"
            ));
            index += 1;
        }
    }
    assert_eq!(index, 63);
    let inherited = include_str!("inherited.inc")
        .replace("/* locals */", &locals)
        .replace("/* load */", &load)
        .replace("/* publish */", &publish)
        .replace("/* copy */", &copy)
        .replace("/* compare */", &compare);
    text.replace_range(start..end, &inherited);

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
