include!("abi.rs");
fn encode<T: Serialize + ?Sized>(v: &T) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}
fn decode<T: serde::de::DeserializeOwned>(op: u32, a: &[u8], z: &[u8]) -> T {
    let data = run(op, a, z).expect("K rejected builder input");
    let mut wire = serde_json::Deserializer::from_slice(&data);
    wire.disable_recursion_limit();
    let result = T::deserialize(&mut wire).unwrap();
    wire.end().unwrap();
    result
}
impl Id {
    pub fn doc(&self) -> String {
        string(18, self.name.as_bytes(), &[])
    }
}
impl Range {
    pub fn in_text(file: impl Into<String>, text: &str, start: usize, end: usize) -> Self {
        let mut r = [0; 4];
        assert!(k::dg_in_text(
            text.as_bytes(),
            u64::try_from(start).unwrap(),
            u64::try_from(end).unwrap(),
            &mut r
        )
        .unwrap());
        let [start, end, line, column] = r.map(|x| usize::try_from(x).unwrap());
        Self {
            file: file.into(),
            start,
            end,
            line,
            column,
        }
    }
}
impl Applicability {
    pub fn describe(self) -> &'static str {
        static LABELS: [std::sync::OnceLock<String>; 3] = [const { std::sync::OnceLock::new() }; 3];
        let value = string(19, &[self as u8 + 1], &[]);
        let slot = &LABELS[self as usize];
        let stable = slot.get_or_init(|| value.clone());
        assert_eq!(stable, &value);
        stable
    }
}
impl Fix {
    pub fn command<S: Into<String>>(
        title: impl Into<String>,
        a: Applicability,
        argv: impl IntoIterator<Item = S>,
    ) -> Self {
        decode(
            38,
            &encode(&(title.into(), a)),
            &encode(&argv.into_iter().map(Into::into).collect::<Vec<String>>()),
        )
    }
    pub fn edit(title: impl Into<String>, a: Applicability, files: Vec<FileEdit>) -> Self {
        decode(39, &encode(&(title.into(), a)), &encode(&files))
    }
}
impl Diagnostic {
    pub fn new(id: Id, message: impl Into<String>) -> Self {
        decode(
            23,
            &encode(&(id.name, id.class, id.severity)),
            message.into().as_bytes(),
        )
    }
    fn update(self, op: u32, v: impl Serialize) -> Self {
        decode(op, &encode(&self), &encode(&v))
    }
    pub fn range(self, value: Range) -> Self {
        self.update(30, value)
    }
    pub fn lost(self, value: impl Into<String>) -> Self {
        self.update(31, value.into())
    }
    pub fn expected(self, value: impl Into<String>) -> Self {
        self.update(32, value.into())
    }
    pub fn actual(self, value: impl Into<String>) -> Self {
        self.update(33, value.into())
    }
    pub fn host_fact(self, host: impl Into<String>, fact: impl Into<String>) -> Self {
        self.update(
            34,
            HostFact {
                host: host.into(),
                fact: fact.into(),
            },
        )
    }
    pub fn related(self, range: Range, note: impl Into<String>) -> Self {
        self.update(
            35,
            Related {
                range,
                note: note.into(),
            },
        )
    }
    pub fn fix(self, value: Fix) -> Self {
        self.update(36, value)
    }
    pub fn consequence(self, value: Diagnostic) -> Self {
        self.update(37, value)
    }
}
