use super::*;
#[derive(Default)]
pub(crate) struct Wire<'a> {
    pub w: Vec<u32>,
    pub b: Vec<u8>,
    pub loans: Vec<&'a Value>,
    lists: bool,
    pub t: [u64; 24],
    pub v: u32,
}
impl<'a> Wire<'a> {
    pub fn new() -> Self {
        Self {
            w: vec![0; 16],
            ..Default::default()
        }
    }
    pub fn reserve(&mut self, n: usize) -> usize {
        let p = self.w.len();
        self.w.resize(p + n, 0);
        p
    }
    pub fn text(&mut self, s: &str) -> (u32, u32) {
        let p = self.b.len();
        self.b.extend(s.as_bytes());
        (p.try_into().unwrap(), s.len().try_into().unwrap())
    }
    pub fn range(&mut self, p: usize, s: &str) {
        (self.w[p], self.w[p + 1]) = self.text(s)
    }
    pub fn shape(&mut self, s: &Shape, plan: Option<(&Plan, TypesId)>, paths: &[String]) -> u32 {
        let p = self.reserve(5);
        self.w[p] = match s {
            Shape::Number => 1,
            Shape::Bool => 2,
            Shape::String => 3,
            Shape::Unit => 4,
            Shape::Option(_) => 5,
            Shape::List(_) => 6,
            Shape::Record(_) => 7,
        };
        match s {
            Shape::List(inner) | Shape::Option(inner) => {
                self.lists |= matches!(s, Shape::List(_));
                if let Some((pl, id)) = plan {
                    self.w[p + 4] = pl.list_maximum(id).map_or(0, |x| x.get())
                }
                self.w[p + 1] = self.shape(
                    inner,
                    plan.and_then(|(pl, id)| Some((pl, pl.type_(id).elem?))),
                    paths,
                );
            }
            Shape::Record(fields) => {
                let f = self.reserve(6 * fields.len());
                self.w[p + 2] = u32::try_from(fields.len()).unwrap();
                self.w[p + 3] = u32::try_from(f).unwrap();
                for (i, (name, sh)) in fields.iter().enumerate() {
                    let j = f + 6 * i;
                    self.range(j, name);
                    self.w[j + 2] = self.shape(
                        sh,
                        plan.map(|(pl, id)| {
                            (pl, pl.fields[pl.type_(id).fields.start as usize + i].ty)
                        }),
                        &[],
                    );
                    if let Some(path) = paths.get(i) {
                        self.range(j + 3, path)
                    }
                }
            }
            Shape::String => {
                if let Some((pl, id)) = plan {
                    let fields = pl.type_(id).fields;
                    self.w[p + 2] = fields.len;
                    self.w[p + 3] = u32::try_from(self.reserve(fields.len as usize * 6)).unwrap();
                    for (i, f) in fields.iter().enumerate() {
                        self.range(self.w[p + 3] as usize + i * 6, pl.str(pl.field(f).name))
                    }
                }
            }
            _ => {}
        }
        u32::try_from(p).unwrap()
    }
    pub fn loan(&mut self, v: &'a Value) -> u32 {
        let p = self.reserve(5);
        self.loans.push(v);
        self.w[p + 4] = u32::try_from(self.loans.len()).unwrap();
        self.w[p] = match v {
            Value::Number(x) => {
                self.w[p + 1] = u32::from_le_bytes(x.to_le_bytes()[..4].try_into().unwrap());
                self.w[p + 2] = u32::from_le_bytes(x.to_le_bytes()[4..].try_into().unwrap());
                1
            }
            Value::Bool(x) => {
                self.w[p + 1] = u32::from(*x);
                2
            }
            Value::Unit => 4,
            Value::Option(x) => {
                if let Some(item) = x {
                    self.w[p + 1] = self.loan(item);
                    self.w[p + 2] = 1
                }
                5
            }
            Value::List(items) | Value::Record(items) => {
                let at = self.reserve(items.len() * 2);
                self.w[p + 1] = u32::try_from(at).unwrap();
                self.w[p + 2] = u32::try_from(items.len()).unwrap();
                for (i, item) in items.iter().enumerate() {
                    self.w[at + 2 * i] = self.loan(item)
                }
                if matches!(v, Value::List(_)) {
                    6
                } else {
                    7
                }
            }
            _ => {
                self.range(p + 1, v.as_str().unwrap());
                3
            }
        };
        u32::try_from(p).unwrap()
    }
    pub fn request_input(
        p: &Plan,
        row: &FetchesRow,
        args: &'a [Value],
        seal: Option<&str>,
    ) -> (Self, Vec<(usize, String)>) {
        let source = &p.sources[row.source.0 as usize];
        let name = p.str(source.name);
        let mut a = Wire::new();
        a.reserve(5);
        for (i, s) in [
            name,
            p.str(row.origin),
            p.str(row.method),
            p.str(row.url),
            p.str(row.document),
            p.str(row.body),
            seal.unwrap_or_default(),
        ]
        .iter()
        .enumerate()
        {
            a.range(i * 2, s)
        }
        a.w[14] = u32::from(seal.is_some());
        let params: Vec<_> = p.fetch_parts(row.params).map(|(n, _)| n).collect();
        let headers: Vec<_> = p.fetch_parts(row.headers).collect();
        let base = a.reserve(3 * params.len());
        a.w[15] = u32::try_from(params.len()).unwrap();
        a.w[16] = u32::try_from(base).unwrap();
        for (i, n) in params.iter().enumerate() {
            a.range(base + 3 * i, n);
            if let Some(v) = args.get(i) {
                a.w[base + 3 * i + 2] = a.loan(v)
            }
        }
        let head = a.reserve(4 * headers.len());
        a.w[17] = u32::try_from(headers.len()).unwrap();
        a.w[18] = u32::try_from(head).unwrap();
        for (i, (k, v)) in headers.iter().enumerate() {
            a.range(head + 4 * i, k);
            a.range(head + 4 * i + 2, v)
        }
        let n = params.len().min(source.params.len as usize).min(args.len());
        let shape = a.reserve(5);
        let values = a.reserve(5);
        let fields = a.reserve(6 * n);
        let slots = a.reserve(2 * n);
        a.w[19] = u32::try_from(shape).unwrap();
        a.w[20] = u32::try_from(values).unwrap();
        a.w[shape..shape + 5].copy_from_slice(&[
            7,
            0,
            u32::try_from(n).unwrap(),
            u32::try_from(fields).unwrap(),
            0,
        ]);
        a.w[values..values + 5].copy_from_slice(&[
            7,
            u32::try_from(slots).unwrap(),
            u32::try_from(n).unwrap(),
            0,
            0,
        ]);
        let mut errors = Vec::new();
        for (i, id) in source.params.iter().take(n).enumerate() {
            let ty = p.source_param(id).ty;
            a.range(fields + 6 * i, params[i]);
            a.w[slots + 2 * i] = a.w[base + 3 * i + 2];
            match Shape::from_plan(p, ty) {
                Ok(s) => a.w[fields + 6 * i + 2] = a.shape(&s, Some((p, ty)), &[]),
                Err(why) => errors.push((i, why)),
            }
        }
        (a, errors)
    }
}
