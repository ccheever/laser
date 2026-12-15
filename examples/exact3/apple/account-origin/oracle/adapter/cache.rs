type Read = Result<Option<String>, SecretError>;

#[derive(Default)]
struct Cache {
    refused: Option<SecretError>,
    keys: Vec<u8>,
    ends: Vec<u32>,
    values: Vec<Read>,
}
impl Cache {
    fn index(&self, name: &str) -> usize {
        crate::k::ao_lookup(&self.keys, &self.ends, name.as_bytes()).unwrap() as usize
    }
    fn put(&mut self, name: &str, value: Read) {
        let i = self.index(name);
        if let Some(slot) = self.values.get_mut(i) {
            *slot = value;
        } else {
            self.keys.extend_from_slice(name.as_bytes());
            self.ends.push(self.keys.len().try_into().unwrap());
            self.values.push(value);
        }
    }
    fn remove(&mut self, name: &str) {
        let i = self.index(name);
        if i == self.values.len() {
            return;
        }
        let n = crate::k::ao_erase(&mut self.keys, &mut self.ends, i as u32).unwrap();
        self.keys.truncate(n as usize);
        self.ends.pop();
        self.values.remove(i);
    }
    fn export(self) -> Answers {
        let mut start = 0;
        let keys = self.ends.into_iter().map(|end| {
            let key = String::from_utf8(self.keys[start..end as usize].to_vec()).unwrap();
            start = end as usize;
            key
        });
        Answers {
            refused: self.refused,
            reads: keys.zip(self.values).collect(),
        }
    }
}
impl From<Answers> for Cache {
    fn from(answers: Answers) -> Self {
        let mut cache = Self {
            refused: answers.refused,
            ..Self::default()
        };
        for (name, value) in answers.reads {
            cache.put(&name, value);
        }
        cache
    }
}
