use super::*;
use std::sync::OnceLock;
pub struct SelectionTable(
    pub(super) contract::DevelopmentTable,
    pub(super) Json,
    pub(super) Tape,
);
pub(super) struct Tape {
    pub(super) buf: Vec<u8>,
    pub(super) t: Vec<u32>,
    records: Vec<u32>,
    index: Vec<u64>,
    count: u32,
    rows: Vec<OnceLock<Json>>,
}
impl std::ops::Deref for SelectionTable {
    type Target = contract::DevelopmentTable;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
const INVALID: &str = "development sites: corrupt table; rebuild the development bundle";
impl Tape {
    fn json(&self, at: u32) -> Json {
        if at == 0 {
            return Json::Null;
        }
        let p = at as usize;
        serde_json::from_slice(&self.buf[self.t[p] as usize..self.t[p + 1] as usize]).unwrap()
    }
    pub(super) fn string(&self, a: u32) -> String {
        let mut dst = vec![0; (self.t[a as usize + 1] - self.t[a as usize]) as usize];
        let n = ffi::es_string(&self.buf, &self.t, a, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as _);
        String::from_utf8(dst).unwrap()
    }
    fn range(&self, c: &[u32]) -> StyleRange {
        StyleRange {
            file: self.string(c[0]),
            start: c[1],
            end: c[2],
            line: c[3],
            col: c[4],
            end_line: c[5],
            end_col: c[6],
        }
    }
    pub(super) fn ranges(&self, a: u32) -> Result<Vec<StyleRange>, String> {
        let mut cells = vec![0; self.t.len() / 4];
        let n = ffi::es_ranges(&self.buf, &self.t, a, &mut cells).unwrap();
        if n == u32::MAX {
            return Err("invalid style ranges".into());
        }
        Ok(cells
            .chunks_exact(7)
            .take(n as usize)
            .map(|v| self.range(v))
            .collect())
    }
    fn parse(s: &[u8]) -> Result<Self, String> {
        let mut buf = vec![0; s.len()];
        let mut t = vec![0; 4 * s.len() + 4];
        let n = ffi::es_parse(s, &mut buf, &mut t).unwrap();
        if n == 0 {
            return Err(INVALID.into());
        }
        t.truncate(n as usize);
        let mut index = vec![0; n as usize / 2];
        let mut records = vec![0; n as usize / 4];
        let r = ffi::es_decode(&buf, &t, &mut index, &mut records).unwrap();
        match r as u32 {
            0 => Ok(Self {
                buf,
                t,
                index,
                records,
                count: (r >> 32) as u32,
                rows: vec![OnceLock::new(); n as usize / 4],
            }),
            1 => Err("invalid selection payload; rebuild development sites".into()),
            2 => Err("invalid omitted table; rebuild development sites".into()),
            3 => Err("invalid omitted key; rebuild development sites".into()),
            4 => Err("invalid omitted refusal; rebuild development sites".into()),
            _ => Err(INVALID.into()),
        }
    }
}
impl SelectionTable {
    pub fn read(bytes: &[u8], plan: &[u8]) -> Result<Self, String> {
        let mut catalogue = vec![0; bytes.len()];
        let p = ffi::es_install(bytes, &mut catalogue).unwrap() as usize;
        let (locations, payload) = match p {
            0 => return Err(INVALID.into()),
            1 => (bytes, b"{}".as_slice()),
            _ => (&catalogue[..p + 28], &bytes[p..bytes.len() - 32]),
        };
        let loc = contract::SourceMap::read_development_table(locations, plan)?;
        Ok(Self(loc, serde_json::json!({}), Tape::parse(payload)?))
    }
    pub fn selection(&self, key: u64) -> Option<&Json> {
        let t = &self.2;
        let a = ffi::es_lookup(&t.buf, &t.t, key, false).unwrap();
        (a != 0).then(|| t.rows[a as usize / 4].get_or_init(|| t.json(a)))
    }
    pub fn token_selection(&self, token: usize, tuple: usize, dark: bool) -> Option<Json> {
        let t = &self.2;
        let mut ids = [0; 3];
        ffi::es_token(&t.buf,&t.t,token as _,tuple as _,dark,&mut ids).unwrap().then(||serde_json::json!({"candidates":t.json(ids[0]),"winner":t.json(ids[1]),"links":t.json(ids[2])}))
    }
    pub fn selection_program(&self) -> Result<Option<Plan>, String> {
        let t = &self.2;
        let mut dst = vec![0; t.t.len() / 4];
        match ffi::es_program(&t.buf, &t.t, &mut dst).unwrap() {
            u32::MAX => Ok(None),
            4294967294 => Err("invalid selection program bytes".into()),
            n => Plan::decode(&dst[..n as usize])
                .map(Some)
                .map_err(|e| e.to_string()),
        }
    }
    pub fn omitted(&self, key: u64) -> Result<Option<OmittedReader>, String> {
        self.omitted_counted(key, &mut 0)
    }
    pub fn omitted_counted(
        &self,
        key: u64,
        visits: &mut usize,
    ) -> Result<Option<OmittedReader>, String> {
        let t = &self.2;
        let scan = if cfg!(test) && self.1["seed_scan"] == true {
            t.count
        } else {
            0
        };
        let mut v = [*visits as u64];
        let r = ffi::es_omitted(&t.index, key, scan, &mut v).unwrap();
        *visits = v[0] as usize;
        let a = (r >> 32) as u32;
        match r as u32 {
            0 if r == 0 => Ok(None),
            0 => {
                let c = &t.records[a as usize - 1..];
                Ok(Some(OmittedReader {
                    token: t.string(c[0]),
                    dial: t.string(c[1]),
                    kind: t.string(c[2]),
                    value: t.string(c[3]),
                    applying: t.range(&c[4..]),
                    alias: t.range(&c[11..]),
                    declaration: t.range(&c[18..]),
                }))
            }
            1 => Err(t.string(a)),
            2 => Err("invalid omitted chain; rebuild development sites".into()),
            k @ 3..=9 => {
                let field=["alias","token","applying","dial","declaration","kind","value"][k as usize-3];
                Err(format!("invalid omitted chain: missing field `{field}`; rebuild development sites"))
            }
            k => Err(format!(
                "invalid omitted chain: unknown field `{}`, expected one of `token`, `applying`, `alias`, `dial`, `declaration`, `kind`, `value`; rebuild development sites",
                t.string(k-32)
            )),
        }
    }
    pub fn selection_reads(plan: &Plan, mut code: exact_plan::Code) -> Result<Vec<String>, String> {
        let mut seen = vec![0; plan.derives.len()];
        let mut stack = vec![0; seen.len() + 1];
        let mut names = Vec::new();
        let mut ends = vec![0];
        let mut cursor = [0; 2];
        loop {
            let data = plan.read_code(plan.code(code)).0;
            let action = ffi::es_walk(data, &mut cursor, &mut seen, &mut stack).unwrap();
            let n = cursor[1] as usize;
            let name = match action {
                0 => break,
                1 => plan.slots.get(n).map(|s| s.name),
                2 => plan.resources.get(n).map(|s| s.name),
                3 => plan.mutations.get(n).map(|s| s.name),
                4 => {
                    code = plan.derives[n].body;
                    continue;
                }
                _ => return Err(format!("DecodeError {{ pc: {} }}", cursor[0])),
            };
            if let Some(name) = name {
                names.extend_from_slice(plan.str(name).as_bytes());
                ends.push(names.len() as u32);
            }
        }
        let mut order = vec![0; ends.len()];
        let n = ffi::es_order(&names, &ends, &mut order).unwrap();
        Ok(order[..n as usize]
            .iter()
            .map(|&i| {
                let j = i as usize;
                String::from_utf8(names[ends[j] as usize..ends[j + 1] as usize].to_vec()).unwrap()
            })
            .collect())
    }
}
