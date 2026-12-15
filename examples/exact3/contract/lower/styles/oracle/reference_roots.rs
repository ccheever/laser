#[derive(Default)]
struct Roots<const COMPUTED: bool>(std::collections::HashMap<String, usize>);

impl<const COMPUTED: bool> Roots<COMPUTED> {
    fn previous(&mut self, data: &[u8], at: usize, name: &str) -> Option<u32> {
        use std::collections::hash_map::Entry;
        match self.0.entry(name.to_owned()) {
            Entry::Occupied(entry) => {
                let first = *entry.get();
                Some(u32::from_le_bytes(data[first..first + 4].try_into().unwrap()))
            }
            Entry::Vacant(entry) => {
                entry.insert(at);
                None
            }
        }
    }
}
