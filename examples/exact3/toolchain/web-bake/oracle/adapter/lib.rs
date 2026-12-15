use std::cell::{Cell, RefCell};
pub mod k {
    include!(concat!(env!("WB_DIR"), "/abi/wb.rs"));
}
include!(concat!(env!("WB_DIR"), "/constants.rs"));

pub struct Work(Cell<[u64; 3]>);
impl Default for Work {
    fn default() -> Self {
        let mut bank = [0; 3];
        assert!(k::wb_work(&mut bank).unwrap());
        Self(Cell::new(bank))
    }
}
impl Work {
    pub fn built(&self) {
        let mut bank = self.0.get();
        assert!(k::wb_built(&mut bank, cfg!(debug_assertions)).unwrap());
        self.0.set(bank);
    }
    fn count(&self, op: u32) {
        let mut bank = self.0.get();
        assert!(k::wb_count(&mut bank, cfg!(debug_assertions), op).unwrap());
        self.0.set(bank);
    }
    #[cfg(debug_assertions)]
    pub fn counts(&self) -> [usize; 3] {
        let mut dst = [0; 3];
        assert!(k::wb_counts(&self.0.get(), &mut dst).unwrap());
        dst.map(|x| x as usize)
    }
}

pub struct Refusal {
    pub id: &'static str,
    pub detail: String,
    pub source: Option<String>,
}
impl Refusal {
    pub fn new(id: &'static str, detail: impl Into<String>) -> Self {
        let detail = detail.into();
        let mut fields = [0; 4];
        assert!(k::wb_new(id.as_bytes(), detail.as_bytes(), &mut fields).unwrap());
        Self {
            id: &id[..fields[0] as usize],
            detail: detail[..fields[1] as usize].into(),
            source: (fields[2] != 0).then(String::new),
        }
    }
    pub fn at(mut self, source: &str) -> Self {
        let mut fields = [0; 4];
        assert!(k::wb_at(source.as_bytes(), &mut fields).unwrap());
        self.source = (fields[2] != 0).then(|| source[..fields[3] as usize].into());
        self
    }
    pub fn render(&self, mode: u32) -> String {
        let source = self.source.as_deref().unwrap_or_default();
        let mut buf = vec![0; 128 + 10 * (self.id.len() + self.detail.len() + source.len())];
        let n = k::wb_refusal(
            self.id.as_bytes(),
            self.detail.as_bytes(),
            source.as_bytes(),
            self.source.is_some(),
            mode,
            &mut buf,
        )
        .unwrap();
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }
}
impl std::fmt::Debug for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render(1))
    }
}
impl serde::Serialize for Refusal {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut order = [0; 3];
        let n = k::wb_fields(self.source.is_some(), &mut order).unwrap() as usize;
        let mut obj = s.serialize_struct("Refusal", n)?;
        for field in &order[..n] {
            match field {
                0 => obj.serialize_field("id", self.id)?,
                1 => obj.serialize_field("detail", &self.detail)?,
                2 => obj.serialize_field("source", &self.source)?,
                _ => unreachable!(),
            }
        }
        obj.end()
    }
}

fn refusal(code: u32, ctx: [u64; 2], mut buf: Vec<u8>) -> Refusal {
    // Map K's static identifiers to Rust literals for the &'static field.
    let mut id = [0; 64];
    let n = k::wb_id(code, &mut id).unwrap() as usize;
    let ids = [
        "web.rust-bake-imports",
        "web.rust-bake-start",
        "web.rust-bake-wasm",
        "web.rust-bake-memory",
        "web.rust-bake-table",
        "web.rust-bake-execution",
        "web.rust-bake-history",
        "web.rust-bake-reply",
    ];
    let name = ids.into_iter().find(|x| x.as_bytes() == &id[..n]).unwrap();
    let len = k::wb_error(code, ctx[0], ctx[1], &mut buf).unwrap();
    buf.truncate(len as usize);
    Refusal::new(name, String::from_utf8(buf).unwrap())
}
pub struct Module {
    bytes: Vec<u8>,
    index: Vec<u32>,
    // wasmi's Engine: which functions have been lazily translated.
    engine: RefCell<Vec<u8>>,
}
impl Module {
    pub fn compile(bytes: &[u8], work: &Work) -> Result<Self, Refusal> {
        let mut index =
            vec![0; k::wb_words(bytes.len().try_into().unwrap_or(u32::MAX)).unwrap() as usize];
        let mut msg = vec![0; 256 + bytes.len().min(MAX_VALUE_BYTES)];
        if bytes.len() > u32::MAX as usize {
            return Err(refusal(6, [0; 2], msg));
        }
        let status = k::wb_compile(bytes, &mut index, &mut msg).unwrap();
        if status != 0 {
            return Err(refusal(status, [0; 2], msg));
        }
        work.count(1);
        let engine = RefCell::new(vec![0; k::wb_engine(&index).unwrap() as usize]);
        Ok(Self {
            bytes: bytes.to_vec(),
            index,
            engine,
        })
    }
    pub fn batch<'a>(&'a self, work: &'a Work) -> Batch<'a> {
        Batch {
            module: self,
            work,
            mode: k::wb_batch().unwrap(),
            last: None,
            first: None,
        }
    }
}
struct Instance {
    state: Vec<u64>,
    memory: Vec<u8>,
}
impl Instance {
    fn open(m: &Module) -> Self {
        Self {
            state: vec![0; k::wb_storage(&m.index).unwrap() as usize],
            memory: vec![0; k::wb_capacity(&m.index).unwrap() as usize],
        }
    }
    fn run(
        &mut self,
        m: &Module,
        input: &[u8],
        name: &str,
        expected: Option<&[u8]>,
    ) -> Result<Vec<u8>, Refusal> {
        let mut bytes = vec![0; MAX_VALUE_BYTES.min(self.memory.len())];
        let mut ctx = [0; 2];
        let mut status = k::wb_evaluate(
            &m.bytes,
            &m.index,
            &mut m.engine.borrow_mut(),
            &mut self.state,
            &mut self.memory,
            expected.is_none(),
            input,
            &mut bytes,
            &mut ctx,
        )
        .unwrap();
        if status == 0 {
            bytes.truncate(ctx[0] as usize);
            if let Some(want) = expected {
                status = k::wb_replay(want, &bytes).unwrap();
            }
        }
        if status != 0 {
            return Err(refusal(status, ctx, vec![0; 256]).at(name));
        }
        Ok(bytes)
    }
}
pub struct Batch<'a> {
    module: &'a Module,
    work: &'a Work,
    mode: u32,
    last: Option<Instance>,
    first: Option<(String, Vec<u8>, Vec<u8>)>,
}
impl Batch<'_> {
    pub fn evaluate(&mut self, input: &[u8]) -> Result<Vec<u8>, Refusal> {
        let mut ctx = [0; 2];
        let status = if input.len() > u32::MAX as usize {
            10
        } else {
            k::wb_request(input, true, &mut ctx).unwrap()
        };
        if status != 0 {
            return Err(refusal(status, ctx, vec![0; 256]));
        }
        let name = std::str::from_utf8(&input[ctx[1] as usize..][..ctx[0] as usize]).unwrap();
        self.work.count(2);
        let mut fresh = Instance::open(self.module);
        let reply = fresh.run(self.module, input, name, None)?;
        let old = self.mode;
        let mut prev = self.last.take();
        let mut action = k::wb_step(old, 0).unwrap();
        self.mode = k::wb_step(old, 6).unwrap();
        loop {
            match action {
                1 => {
                    self.first = Some((name.into(), input.to_vec(), reply.clone()));
                    break;
                }
                2 => break,
                3 => {
                    prev.as_mut()
                        .unwrap()
                        .run(self.module, input, name, Some(&reply))?;
                }
                4 => {
                    self.mode = k::wb_step(old, 7).unwrap();
                    let (src, req, answer) = self.first.take().unwrap();
                    prev.as_mut()
                        .unwrap()
                        .run(self.module, &req, &src, Some(&answer))?;
                }
                _ => unreachable!(),
            }
            action = k::wb_step(old, action).unwrap();
        }
        self.mode = action;
        self.last = Some(fresh);
        Ok(reply)
    }
    pub fn finish(mut self) -> Result<(), Refusal> {
        let action = k::wb_finish(self.mode).unwrap();
        if action == 6 {
            panic!("first reply has its instance");
        }
        if action == 4 {
            let (src, req, answer) = self.first.take().unwrap();
            self.last
                .take()
                .unwrap()
                .run(self.module, &req, &src, Some(&answer))?;
        }
        Ok(())
    }
}
