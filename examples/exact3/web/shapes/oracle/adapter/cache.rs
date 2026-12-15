#[derive(Default)]
struct ContentIndex(Vec<(String, Content)>);
impl ContentIndex {
    fn locate(&self, text: &str) -> (bool, usize) {
        let fields = std::iter::once(text)
            .chain(self.0.iter().map(|r| r.0.as_str()))
            .collect::<Vec<_>>();
        let reply = crate::shapes_bridge::emit(63, &[], &fields);
        (reply.starts_with('H'), reply[1..].parse().unwrap())
    }
    fn get(&self, text: &str) -> Option<&Content> {
        let (hit, i) = self.locate(text);
        hit.then(|| &self.0[i].1)
    }
    fn load(&mut self, source: &str) -> Result<&Content, String> {
        let (hit, i) = self.locate(source);
        if !hit {
            self.0.insert(i, (source.to_owned(), parse(source)?));
        }
        Ok(&self.0[i].1)
    }
}
