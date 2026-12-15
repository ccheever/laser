use super::*;
use std::sync::OnceLock;
pub struct SelectionTable(
    pub(super) contract::DevelopmentTable,
    pub(super) Json,
    pub(super) Tape,
);
pub(super) struct Tape {
    buf: Vec<u8>,
    t: Vec<u32>,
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
    fn parse(s: &[u8]) -> Result<Self, String> {
        let mut buf = vec![0; s.len()];
        let mut t = vec![0; 4 * s.len() + 4];
        let n = ffi::es_parse(s, &mut buf, &mut t).unwrap();
        if n == 0 {
            return Err(INVALID.into());
        }
        t.truncate(n as usize);
        let mut index = vec![0; n as usize / 2];
        let r = ffi::es_decode(&buf, &t, &mut index).unwrap();
        match r as u32 {
            0 => Ok(Self {
                buf,
                t,
                index,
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
        let mut scan = 0;
        #[cfg(test)]
        if self.1["seed_scan"] == true {
            scan = t.count;
        }
        let mut v = [*visits as u64];
        let r = ffi::es_omitted(&t.index, key, scan, &mut v).unwrap();
        *visits = v[0] as usize;
        let a = (r >> 32) as u32;
        match r as u32 {
            0 if r == 0 => Ok(None),
            0 => serde_json::from_value(t.json(a))
                .map(Some)
                .map_err(|e| e.to_string()),
            1 => Err(t.json(a).as_str().unwrap().to_owned()),
            2 => Err("invalid omitted chain; rebuild development sites".into()),
            3 => Err(
                "invalid omitted chain: missing field `alias`; rebuild development sites".into(),
            ),
            k => Err(format!(
                "invalid omitted chain: unknown field `{}`; rebuild development sites",
                t.json(k).as_str().unwrap()
            )),
        }
    }
    pub fn selection_reads(plan: &Plan, mut code: exact_plan::Code) -> Result<Vec<String>, String> {
        let mut seen = vec![0; plan.derives.len()];
        let mut stack = vec![0; seen.len() + 1];
        let mut names = Vec::new();
        let mut ends = vec![0];
        loop {
            for item in exact_plan::bytecode::instructions(plan.read_code(plan.code(code)).0) {
                let i = item.map_err(|e| format!("{e:?}"))?;
                let n = i.args[0] as usize;
                let name = match ffi::es_reads(i.op as _, n as _, &mut seen, &mut stack).unwrap() {
                    1 => plan.slots.get(n).map(|s| s.name),
                    2 => plan.resources.get(n).map(|s| s.name),
                    3 => plan.mutations.get(n).map(|s| s.name),
                    _ => None,
                };
                if let Some(name) = name {
                    names.extend_from_slice(plan.str(name).as_bytes());
                    ends.push(names.len() as u32);
                }
            }
            if ffi::es_reads(256, 0, &mut seen, &mut stack).unwrap() == 0 {
                break;
            }
            code = plan.derives[stack[stack[0] as usize + 1] as usize].body;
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
