#[derive(Default)]
struct Packet(Vec<u8>);

impl Packet {
    fn row(&mut self, tag: u32, x: u32, y: u32, z: u32, a: &str, b: &str, c: &[u8]) {
        for word in [tag, x, y, z, a.len() as u32, b.len() as u32, c.len() as u32] {
            self.0.extend(word.to_le_bytes());
        }
        self.0.extend(a.as_bytes());
        self.0.extend(b.as_bytes());
        self.0.extend(c);
    }
    fn simple(&mut self, tag: u32, x: u32, y: u32, z: u32) {
        self.row(tag, x, y, z, "", "", &[]);
    }
    fn named(&mut self, tag: u32, x: u32, name: &str) {
        self.row(tag, x, 0, 0, name, "", &[]);
    }
}
