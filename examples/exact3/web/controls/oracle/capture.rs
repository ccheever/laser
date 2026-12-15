fn snapshot(row: serde_json::Value) {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("CONTROL_TRACE").unwrap())
        .unwrap();
    let line = serde_json::json!([std::thread::current().name(), row]).to_string();
    f.write_all(format!("{line}\n").as_bytes()).unwrap();
}

impl Hooks {
    fn capture_bytes(&self, op: u32, arg: bool, bytes: &str) {
        snapshot(serde_json::json!([
            op,
            self.control_mask(),
            self.text_node.unwrap_or(0),
            self.control_reader(),
            arg as u8,
            bytes
        ]));
    }
    fn capture_rows(&self, op: u32, arg: bool, r: &RowHooks) {
        for (i, text) in [
            r.attrs.as_str(),
            &r.record,
            &r.binding,
            r.rebind.as_deref().unwrap_or(""),
            &r.listeners,
            r.press,
            r.click,
        ]
        .iter()
        .enumerate()
        {
            self.capture_bytes(op + i as u32, arg, text);
        }
    }
}
