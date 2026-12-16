pub(super) struct Projection(Vec<u8>);

impl Projection {
    fn new() -> Self {
        let mut projection = Projection(vec![0; 12]);
        projection.edit(0, 0, &[]);
        projection
    }
    fn request(&self, op: u32, key: u32, extra: &[u8]) -> Vec<u8> {
        let mut b = words([op, key]);
        b.extend_from_slice(&self.0);
        b.extend_from_slice(extra);
        invoke(cli_k::cli_bake_projection, &b, b.len() + 16)
    }
    fn edit(&mut self, op: u32, key: u32, extra: &[u8]) -> u32 {
        let d = self.request(op, key, extra);
        self.0 = d[4..].to_vec();
        word(&d, 0)
    }
    fn frame(&self, id: u32) -> Frame {
        let d = self.request(6, id, &[]);
        let at = |i| f32::from_bits(word(&d, i));
        Frame {
            x: at(0),
            y: at(4),
            width: at(8),
            height: at(12),
        }
    }
}
