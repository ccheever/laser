#[derive(Clone)]
struct Bank {
    table: Vec<u32>,
    names: Vec<u8>,
    callbacks: Vec<Carrier>,
}
impl Default for Bank {
    fn default() -> Self {
        Self {
            table: vec![0; 5],
            names: vec![0; 16],
            callbacks: vec![],
        }
    }
}
impl Bank {
    fn insert(&mut self, key: &str, callback: Carrier) {
        let tag = match &callback {
            Carrier::Plain(_) => 0,
            Carrier::InPlace(_) => 1,
            Carrier::Candidate(_) => 2,
            Carrier::Staged(_) => 3,
        };
        loop {
            let n = crate::k::host_register(&mut self.table, &mut self.names, key.as_bytes(), tag)
                .unwrap();
            if n == -1 {
                assert!(self.table.len().min(self.names.len()) < u32::MAX as usize);
                self.table.resize((self.table.len() * 2).min(u32::MAX as usize), 0);
                self.names.resize((self.names.len() * 2 + key.len()).min(u32::MAX as usize), 0);
                continue;
            }
            assert!(n >= 0);
            let i = n as usize;
            if i == self.callbacks.len() {
                self.callbacks.push(callback)
            } else {
                self.callbacks[i] = callback
            }
            return;
        }
    }
    fn get(&self, key: &str) -> Option<&Carrier> {
        let n = crate::k::host_lookup(&self.table, &self.names, key.as_bytes()).unwrap();
        self.callbacks.get(usize::try_from(n).ok()?)
    }
    fn carries(&self, key: &str, in_place: bool) -> bool {
        crate::k::host_carries(&self.table, &self.names, key.as_bytes(), in_place).unwrap()
    }
}
fn launch_error(key: &str, reported: Option<&str>) -> String {
    let mut buf = vec![0; (key.len() + reported.unwrap_or("").len() + 100).min(u32::MAX as usize)];
    let n = crate::k::host_launch_error(
        key.as_bytes(),
        reported.unwrap_or("").as_bytes(),
        reported.is_some(),
        &mut buf,
    )
    .unwrap();
    assert!(n >= 0);
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}
