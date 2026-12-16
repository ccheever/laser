fn capture(kind: &str, p: Pack, nested: &[usize], result: &str) {
    if let Some(dir) = std::env::var_os("SYMBOL_CAPTURE") {
        use std::io::Write;
        let path = std::path::PathBuf::from(dir).join(std::process::id().to_string());
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        let links = p.offsets().to_vec();
        let line = serde_json::json!([kind, p.finish(), links, nested, result]);
        writeln!(file, "{}", line).unwrap();
    }
}
impl Graph {
    fn json(&self, sources: &Sources, name: Option<&str>, errors: &[CompileError]) -> String {
        let result = self.original_json(sources, name, errors);
        let elements = self.element_packet(sources);
        let offsets = elements.offsets().to_vec();
        let packet = self.packet(sources, name, errors, &elements.finish());
        let kind = if self.editor {
            "editor_symbols_json"
        } else {
            "symbols_json"
        };
        capture(kind, packet, &offsets, &result);
        result
    }
}

// Test-only observation. The field tests call compile, so replay their
// exact source as an additional editor workload. No runtime claim follows.
pub(crate) fn observe_field(src: &str) {
    if let Some(dir)=std::env::var_os("SYMBOL_CAPTURE") {
        let thread=std::thread::current();
        let Some(name)=thread.name().filter(|s| s.starts_with("visible_fields::")) else {return};
        let root=std::path::PathBuf::from(dir).parent().unwrap().join("field-inputs");
        std::fs::create_dir_all(&root).unwrap();
        let path=root.join("field.contract");
        std::fs::write(&path,src).unwrap();
        use std::io::Write;
        let mut log=std::fs::OpenOptions::new().create(true).append(true).open(root.join("calls")).unwrap();
        writeln!(log,"{}",serde_json::json!([name,src])).unwrap();
        let _=editor_symbols_json(&path,None);
    }
}
