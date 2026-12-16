// Immutable transport. IDs are byte offsets to lists, strings or tuples.
// Lists are word counts and that many IDs. Tuples omit the count.
use contract_lower::params::ParamToken;
use exact_forma::Token;

pub struct Packet(pub Vec<u8>);
impl Packet {
    pub fn new(width: usize) -> Self {
        Self(vec![0; width * 4])
    }
    pub fn pos(&self) -> u32 {
        self.0.len().try_into().unwrap()
    }
    pub fn put(&mut self, index: usize, v: u32) {
        self.0[4 * index..4 * index + 4].copy_from_slice(&v.to_le_bytes());
    }
    pub fn tuple(&mut self, row: &[u32]) -> u32 {
        let id = self.pos();
        for v in row {
            self.0.extend_from_slice(&v.to_le_bytes());
        }
        id
    }
    pub fn string(&mut self, s: &str) -> u32 {
        self.bytes(s.as_bytes())
    }
    pub fn bytes(&mut self, s: &[u8]) -> u32 {
        let id = self.tuple(&[s.len().try_into().unwrap()]);
        self.0.extend_from_slice(s);
        id
    }
    pub fn list(&mut self, ids: &[u32]) -> u32 {
        let start = self.tuple(&[ids.len().try_into().unwrap()]);
        self.tuple(ids);
        start
    }
    pub fn strings(&mut self, ss: &[String]) -> u32 {
        let ids: Vec<_> = ss.iter().map(|s| self.string(s)).collect();
        self.list(&ids)
    }
    pub fn param(&mut self, p: &ParamToken) -> u32 {
        let token = self.string(&p.token);
        let full = self.string(&p.full);
        let default = self.string(&p.param.default);
        let identity = self.string(&p.identity);
        self.tuple(&[token, full, default, identity])
    }
    fn line(&mut self, t: &Token) -> u32 {
        let name = self.string(&t.name.value);
        let value = self.string(&t.value.value);
        let whens: Vec<_> = t
            .whens
            .iter()
            .map(|w| {
                let conds: Vec<_> = w
                    .conds
                    .iter()
                    .map(|(k, v)| {
                        let k = self.string(k);
                        let v = self.string(v);
                        self.tuple(&[k, v])
                    })
                    .collect();
                let cs = self.list(&conds);
                let v = self.string(&w.value.value);
                self.tuple(&[cs, v])
            })
            .collect();
        let whens = self.list(&whens);
        self.tuple(&[name, value, t.name.line, whens])
    }
    fn lines(&mut self, ts: &[Token]) -> u32 {
        let ids: Vec<_> = ts.iter().map(|t| self.line(t)).collect();
        self.list(&ids)
    }
    fn design(&mut self, d: &exact_forma::Design) -> u32 {
        let tokens = self.lines(&d.tokens);
        let icons = self.lines(&d.icons);
        let params = self.lines(&d.params);
        let axes: Vec<_> = d
            .axes
            .iter()
            .map(|a| {
                let k = self.string(&a.name.value);
                let vs = self.strings(&a.values);
                self.tuple(&[k, vs, a.under_dark.into()])
            })
            .collect();
        let axes = self.list(&axes);
        self.tuple(&[tokens, icons, params, axes])
    }
    pub fn pack(d: &Designs<'_>) -> Self {
        let mut b = Self::new(6);
        let f = b.string(d.file);
        let ts: Vec<_> = d.app_params.tokens.iter().map(|p| b.param(p)).collect();
        let ps = b.list(&ts);
        let ids = b.strings(&d.app_params.identities);
        let app = b.design(d.app.as_ref().unwrap_or(&Default::default()));
        let packages: Vec<_> = d
            .packages
            .iter()
            .map(|(s, d)| {
                let home = b.string(&s.home);
                let name = s.package.as_ref().map_or(u32::MAX, |n| b.string(n));
                let body = b.design(d);
                b.tuple(&[home, name, body])
            })
            .collect();
        let pkgs = b.list(&packages);
        let roles = b.strings(&d.roles);
        for (i, id) in [f, ps, ids, app, pkgs, roles].into_iter().enumerate() {
            b.put(i, id);
        }
        b
    }
}
