// The published API lends &Content. Hold only the payload slots and K's
// opaque index. K owns both levels of the (site, source) lookup.
#[derive(Default)]
struct ContentIndex {
    state: String,
    documents: Vec<Content>,
}

impl ContentIndex {
    fn get(&self, site: usize, text: &str) -> Option<&Content> {
        let args = [3, 1, site.try_into().unwrap()];
        let reply = crate::shapes_bridge::observed_emit(73, &args, &[&self.state, text]);
        match reply.as_bytes()[0] {
            b'M' => None,
            b'H' => Some(&self.documents[reply[1..].parse::<usize>().unwrap()]),
            _ => unreachable!(),
        }
    }

    fn load(&mut self, site: usize, text: &str) -> Result<&Content, String> {
        let args = [2, 1, site.try_into().unwrap()];
        let reply = crate::shapes_bridge::observed_emit(73, &args, &[&self.state, text]);
        let i = match reply.as_bytes()[0] {
            b'H' => reply[1..].parse::<usize>().unwrap(),
            b'I' => {
                let (handle, next) = reply[1..].split_once('\n').unwrap();
                let i = handle.parse::<usize>().unwrap();
                assert_eq!(i, self.documents.len());
                // A bad document must leave the prior index unchanged.
                self.documents.push(parse(text)?);
                self.state = next.to_owned();
                i
            }
            _ => unreachable!(),
        };
        Ok(&self.documents[i])
    }
}
