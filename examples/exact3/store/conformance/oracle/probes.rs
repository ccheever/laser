// An empty schedule still performs the invalid read, reopen and destroy
// probes. Observe their keys even when two distinct keys both miss.
struct Recording(Directories);
struct Reader(Memory);

impl StoreDirectory for Recording {
    type Handle = Reader;
    fn open(&self, dir: &Path, epoch: u64) -> Result<Reader, Refusal> {
        self.0.open(dir, epoch).map(Reader)
    }
    fn open_next(&self, dir: &Path) -> Result<(Reader, u64), Refusal> {
        self.0.open_next(dir).map(|(m, n)| (Reader(m), n))
    }
    fn open_next_when(
        &self,
        dir: &Path,
        admit: &mut exact_store_api::Admission<'_>,
    ) -> Result<Option<(Reader, u64)>, Refusal> {
        self.0
            .open_next_when(dir, admit)
            .map(|v| v.map(|(m, n)| (Reader(m), n)))
    }
    fn close(&self, h: Reader) -> Result<(), Refusal> {
        self.0.close(h.0)
    }
    fn destroy(&self, dir: &Path) -> Result<(), Refusal> {
        self.0.destroy(dir)
    }
}
impl Store for Reader {
    fn get(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        println!("probe get {key:?}");
        self.0.get(key)
    }
    fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        println!("probe many {keys:?}");
        self.0.get_many(keys)
    }
    fn range(
        &self,
        r: Range<'_>,
        visitor: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Refusal> {
        self.0.range(r, visitor)
    }
    fn commit(&mut self, b: &Batch, d: Durability) -> Result<(), Refusal> {
        self.0.commit(b, d)
    }
    fn maintain(&mut self) -> Result<bool, Refusal> {
        self.0.maintain()
    }
    fn space(&self) -> Result<Space, Refusal> {
        self.0.space()
    }
}
