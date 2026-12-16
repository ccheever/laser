// Keep Rust engine values alive while their one-based handles are in K.
// The K directory alone publishes a pair and advances each reader.
fn grow<T: Default + Clone>(loan: &mut Vec<T>) -> bool {
    let n = k::ses_checks_grow(loan.len().try_into().unwrap(), u32::MAX).unwrap();
    if n == 0 {
        return false;
    }
    loan.resize(n as usize, T::default());
    true
}

#[derive(Default)]
pub(crate) struct Hits {
    directory: Vec<u64>,
    objects: Vec<Option<Hit>>,
}

impl Hits {
    pub fn len(&self) -> usize {
        k::ses_checks_count(&self.directory).unwrap() as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn push(&mut self, event: u32, hit: Hit) {
        let id = event;
        self.objects.push(Some(hit));
        loop {
            let result = k::ses_checks_hit(&mut self.directory, event, id, id).unwrap();
            if result != -1 {
                assert_eq!(result, i64::from(event));
                return;
            }
            assert!(grow(&mut self.directory));
        }
    }

    fn indices(&self, first: usize) -> impl Iterator<Item = usize> + '_ {
        let mut observed = [u32::try_from(first).unwrap()];
        (first..self.len()).map(move |_| {
            let pair = k::ses_checks_next(&self.directory, &mut observed).unwrap();
            assert_ne!(pair, 0);
            assert_eq!(pair >> 32, pair as u32 as u64);
            pair as u32 as usize - 1
        })
    }

    pub fn from(&self, first: usize) -> impl Iterator<Item = &Hit> {
        self.indices(first)
            .map(|i| self.objects[i].as_ref().unwrap())
    }

    pub fn take(&mut self) -> Vec<Hit> {
        let mut objects = std::mem::take(&mut self.objects);
        let hits = self
            .indices(0)
            .map(|i| objects[i].take().unwrap())
            .collect();
        assert!(k::ses_checks_take(&mut self.directory, objects.len().try_into().unwrap()).unwrap());
        hits
    }
}

#[derive(Default)]
struct Errors {
    directory: Vec<u64>,
    data: Vec<u8>,
}

impl Errors {
    fn push(&mut self, message: String) {
        loop {
            let n =
                k::ses_checks_log(&mut self.directory, &mut self.data, message.as_bytes()).unwrap();
            if n != -1 {
                assert!(n > 0);
                return;
            }
            assert!(grow(&mut self.directory) | grow(&mut self.data));
        }
    }

    fn messages(&self) -> Vec<String> {
        let n = k::ses_checks_count(&self.directory).unwrap();
        (0..n)
            .map(|i| {
                let mut bytes = Vec::new();
                loop {
                    let len =
                        k::ses_checks_read(&self.directory, &self.data, i, &mut bytes).unwrap();
                    if len != -1 {
                        bytes.truncate(len.try_into().unwrap());
                        return String::from_utf8(bytes).unwrap();
                    }
                    assert!(grow(&mut bytes));
                }
            })
            .collect()
    }
}
