// Borrow K's two output slices. The Rust companion APIs require owned
// Strings and Vecs. No JSON keys, token traversal, defaults or enum map.
struct Arguments {
    tables: Vec<Table>,
    digests: Vec<u64>,
    header: Vec<Field>,
    table_names: Vec<String>,
    enums: Vec<(String, Vec<String>)>,
}

struct Loan<'a> {
    words: std::slice::Iter<'a, u64>,
    pool: &'a [u8],
}

impl<'a> Loan<'a> {
    fn new(words: &'a [u64], pool: &'a [u8]) -> Self {
        Self {
            words: words.iter(),
            pool,
        }
    }
    fn word(&mut self) -> u64 {
        *self.words.next().unwrap()
    }
    fn string(&mut self) -> String {
        let n = self.word();
        self.bytes(n)
    }
    fn bytes(&mut self, n: u64) -> String {
        let (text, rest) = self.pool.split_at(n.try_into().unwrap());
        self.pool = rest;
        std::str::from_utf8(text).unwrap().to_owned()
    }
    fn strings(&mut self) -> Vec<String> {
        (0..self.word()).map(|_| self.string()).collect()
    }
    fn fields(&mut self) -> Vec<Field> {
        (0..self.word())
            .map(|_| Field {
                name: self.string(),
                codec: self.string(),
            })
            .collect()
    }
    fn arguments(&mut self) -> Arguments {
        let (digests, tables) = (0..self.word())
            .map(|_| {
                (
                    self.word(),
                    Table {
                        name: self.string(),
                        omit_empty_tail: self.word() != 0,
                        format_extension: self.word() != 0,
                        component_extension: self.word() != 0,
                        component_frames_extension: self.word() != 0,
                        paginated_extension: self.word() != 0,
                        fields: self.fields(),
                    },
                )
            })
            .unzip();
        Arguments {
            tables,
            digests,
            header: self.fields(),
            table_names: self.strings(),
            enums: (0..self.word())
                .map(|_| (self.string(), self.strings()))
                .collect(),
        }
    }
}

fn generate_source(input: &[u8]) -> Result<(Vec<u8>, Arguments), (u32, String)> {
    let mut n = input.len().saturating_add(64).min(u32::MAX as usize);
    loop {
        let mut source = vec![0; n];
        let mut words = vec![0; n];
        let mut pool = vec![0; n];
        let size = k::plan_schema_build(
            input,
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut source,
            &mut words,
            &mut pool,
        )
        .unwrap();
        if size < -1 {
            let mut stage = [0];
            let count = k::plan_schema_reason(
                input,
                &mut stage,
                &mut vec![0; n],
                &mut vec![0; n],
                &mut source,
            )
            .unwrap();
            if count != -1 {
                assert!(count > 0);
                source.truncate(count as usize);
                return Err((stage[0], String::from_utf8(source).unwrap()));
            }
        }
        if size < 0 {
            assert!(n < u32::MAX as usize, "schema output size overflow");
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        assert!(size > 0);
        source.truncate(size as usize);
        return Ok((source, Loan::new(&words, &pool).arguments()));
    }
}
