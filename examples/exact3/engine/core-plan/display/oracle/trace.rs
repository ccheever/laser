impl From<Vec<u32>> for Query {
    fn from(a: Vec<u32>) -> Self {
        Self { a, text: vec![] }
    }
}

impl Query {
    pub fn trace(&self, op: u32, value: u32) {
        use std::io::Write;
        if let Some(path) = std::env::var_os("DISPLAY_TRACE") {
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            let line = self.vector(op, value, &[], &[]) + "\n";
            f.write_all(line.as_bytes()).unwrap();
        }
    }
}
