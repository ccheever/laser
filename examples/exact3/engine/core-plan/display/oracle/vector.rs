impl Query {
    pub fn vector(&self, op: u32, value: u32, words: &[u32], bytes: &[u8]) -> String {
        fn hex(b: &[u8]) -> String {
            b.iter().map(|x| format!("{x:02x}")).collect()
        }
        fn csv(a: &[u32]) -> String {
            a.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
        }
        format!(
            "{op}\t{}\t{}\t{value}\t{}\t{}",
            csv(&self.a),
            hex(&self.text),
            csv(words),
            hex(bytes)
        )
    }
}
