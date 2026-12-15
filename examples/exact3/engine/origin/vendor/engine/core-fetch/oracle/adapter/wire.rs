use super::*;
#[derive(Default)]
pub(crate) struct Wire<'a> {
    pub w: Vec<u32>,
    pub b: Vec<u8>,
    pub loans: Vec<&'a Value>,
    identities: std::collections::HashMap<(u32, usize), u32>,
    lists: bool,
    pub t: [u64; 24],
    pub v: u32,
    pub resource: u32,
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
    pub fn plan(&mut self, p: &Plan, ty: TypesId, paths: &[String]) -> Result<u32, String> {
        let spec = http::spec(p, ty);
        let nw = self.w.len();
        let nb = self.b.len();
        self.reserve(6 * spec.len() + 5);
        self.b.resize(nb + spec.len() + 128, 0);
        let mut info = [0; 3];
        let root = if spec.is_empty() { ty.0 } else { 0 };
        let id = http::diag::fetch_plan(
            &spec,
            root,
            nw.try_into().unwrap(),
            nb.try_into().unwrap(),
            &mut self.w,
            &mut self.b,
            &mut info,
        )
        .unwrap();
        assert_ne!(id, 0, "plan transport capacity");
        self.b.truncate(info[1] as usize);
        if id == 1 {
            self.w.truncate(nw);
            return Err(String::from_utf8(self.b.split_off(nb)).unwrap());
        }
        self.w.truncate(info[0] as usize);
        self.lists |= info[2] != 0;
        if !paths.is_empty() {
            let at = self.reserve(paths.len() * 2);
            for (i, path) in paths.iter().enumerate() {
                self.range(at + 2 * i, path);
            }
            k::fetch_paths(&mut self.w, id, at as u32, paths.len() as u32).unwrap();
        }
        Ok(id)
    }
    #[cfg(test)]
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
                self.w[p + 2] = fields.len() as u32;
                self.w[p + 3] = f as u32;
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
                    self.w[p + 3] = self.reserve(fields.len as usize * 6) as u32;
                    for (i, f) in fields.iter().enumerate() {
                        self.range(self.w[p + 3] as usize + i * 6, pl.str(pl.field(f).name))
                    }
                }
            }
            _ => {}
        }
        p as u32
    }
    pub fn loan(&mut self, v: &'a Value) -> u32 {
        // The wire carries stable indices, never process addresses. Preserve
        // repeated references even when reached via different slots.
        let key = match v {
            Value::HeapStr(_) => Some((3, v.as_str().unwrap().as_ptr() as usize)),
            Value::Option(Some(x)) => Some((5, std::rc::Rc::as_ptr(x) as usize)),
            Value::List(x) => Some((6, x.addr())),
            Value::Record(x) => Some((7, x.addr())),
            _ => None,
        };
        if let Some(k) = key {
            if let Some(&id) = self.identities.get(&k) {
                return id;
            }
            self.identities.insert(k, self.w.len() as u32);
        }
        let p = self.reserve(5);
        self.loans.push(v);
        self.w[p + 4] = self.loans.len() as u32;
        self.w[p] = match v {
            Value::Number(x) => {
                self.w[p + 1] = x.to_bits() as u32;
                self.w[p + 2] = (x.to_bits() >> 32) as u32;
                1
            }
            Value::Bool(x) => {
                self.w[p + 1] = *x as u32;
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
                self.w[p + 1] = at as u32;
                self.w[p + 2] = items.len() as u32;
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
        p as u32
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
        a.w[14] = seal.is_some() as u32;
        let params: Vec<_> = p.fetch_parts(row.params).map(|(n, _)| n).collect();
        let headers: Vec<_> = p.fetch_parts(row.headers).collect();
        let base = a.reserve(3 * params.len());
        a.w[15] = params.len() as u32;
        a.w[16] = base as u32;
        for (i, n) in params.iter().enumerate() {
            a.range(base + 3 * i, n);
            if let Some(v) = args.get(i) {
                a.w[base + 3 * i + 2] = a.loan(v)
            }
        }
        let head = a.reserve(4 * headers.len());
        a.w[17] = headers.len() as u32;
        a.w[18] = head as u32;
        for (i, (k, v)) in headers.iter().enumerate() {
            a.range(head + 4 * i, k);
            a.range(head + 4 * i + 2, v)
        }
        let mut errors = Vec::new();
        let shapes = a.reserve(source.params.len as usize);
        for (i, id) in source.params.iter().enumerate() {
            match a.plan(p, p.source_param(id).ty, &[]) {
                Ok(ty) => a.w[shapes + i] = ty,
                Err(why) => errors.push((i, why)),
            }
        }
        let start = a.reserve(10 + 8 * params.len());
        k::fetch_variables(&mut a.w, shapes as u32, source.params.len, start as u32).unwrap();
        (a, errors)
    }
    pub fn value(&self, id: u32) -> Value {
        let p = id as usize;
        let a = self.w[p + 1] as usize;
        let n = self.w[p + 2] as usize;
        let loan = self.w[p + 4] as usize;
        if loan != 0 {
            return self.loans[loan - 1].clone();
        }
        let items = || (0..n).map(|i| self.value(self.w[a + 2 * i])).collect();
        match self.w[p] {
            1 => Value::Number(f64::from_bits(a as u64 | ((n as u64) << 32))),
            2 => Value::Bool(a != 0),
            3 => Value::str(std::str::from_utf8(&self.b[a..a + n]).unwrap()),
            4 => Value::Unit,
            5 if a == 0 => Value::NONE,
            5 => Value::some(self.value(a as u32)),
            6 => Value::list(items()),
            7 => Value::record(items()),
            _ => unreachable!(),
        }
    }
    pub fn counts(&self) -> Counts {
        let t = self.t;
        if !cfg!(debug_assertions) {
            return Counts::default();
        }
        Counts {
            bytes: t[0],
            numbers: t[1],
            values: t[2],
            built: t[3],
            copied: t[4],
            #[cfg(test)]
            converted: t[5],
            #[cfg(debug_assertions)]
            kind_inspections: t[6] as usize,
            ..Default::default()
        }
    }
    pub fn mismatch(&self) -> Option<MappedFieldFailure> {
        let t = self.t;
        (t[10] != 0).then(|| MappedFieldFailure {
            row: t[8] as usize,
            slot: (t[9] != u32::MAX as u64).then_some(t[9] as usize),
            expected: match t[10] {
                1 | 2 | 3 | 7 => kind(t[10]),
                _ => "declared type",
            },
            actual: kind(t[11]),
        })
    }
    pub fn result(&self) -> Option<Value> {
        (self.v != 0).then(|| self.value(self.v))
    }
    pub fn run(mut self, s: &[u8], budget: (u64, usize)) -> Self {
        let (nw, nb) = (self.w.len(), self.b.len());
        self.w[0] = nw.try_into().unwrap();
        self.w[1] = nb.try_into().unwrap();
        // Preflight space for list frames. Retry only on explicit capacity
        // refusal. Preserve every charge from abandoned attempts.
        let mut size = if self.lists { 2048 + s.len() * 4 } else { 8192 };
        let mut spent = [0u64; 7];
        loop {
            self.w.resize(nw + size, 0);
            self.b
                .resize(nb + if self.lists { size / 4 + 2048 } else { size }, 0);
            self.v = k::fetch_select(
                s,
                &mut self.w,
                &mut self.b,
                &mut self.t,
                budget.0,
                budget.1 as u64,
            )
            .unwrap();
            for (n, charge) in spent.iter_mut().zip(self.t) {
                *n += charge
            }
            if self.t[7] != 2 {
                self.t[..7].copy_from_slice(&spent);
                break;
            }
            size *= 2;
        }
        #[cfg(test)]
        for _ in 0..self.t[22] {
            crate::listed::tests::compared();
        }
        self
    }
}
pub fn kind(tag: u64) -> &'static str {
    match tag {
        0 => "missing",
        1 => "number",
        2 => "boolean",
        3 => "string",
        4 => "null",
        6 => "array",
        7 => "object",
        8 => "string over 4096 bytes",
        _ => "invalid pointer",
    }
}
#[cfg(test)]
pub fn execute<'a>(
    shape: &Shape,
    plan: Option<(&Plan, TypesId)>,
    path: &str,
    held: Option<&'a Value>,
    flags: u32,
    paths: &[String],
    cursor: Option<&str>,
    s: &[u8],
    budget: (u64, usize),
) -> Wire<'a> {
    let mut a = Wire::new();
    a.w[2] = a.shape(shape, plan, paths);
    project(a, path, held, flags, paths, cursor, s, budget)
}
pub fn project<'a>(
    mut a: Wire<'a>,
    path: &str,
    held: Option<&'a Value>,
    flags: u32,
    paths: &[String],
    cursor: Option<&str>,
    s: &[u8],
    budget: (u64, usize),
) -> Wire<'a> {
    if let Some(v) = held {
        a.w[3] = a.loan(v)
    }
    if k::fetch_hook(false, flags & 1024 != 0, false, 0).unwrap() == 2 {
        a.resource = k::fetch_open_listing(&mut a.w).unwrap();
    }
    a.range(4, path);
    a.w[6] = flags;
    if let Some(c) = cursor {
        a.range(7, c);
        a.w[6] |= 512
    }
    a.w[9] = paths.len() as u32;
    a.run(s, budget)
}
