use crate::transport::{list, push, Raw, Spec, Words};
fn call(h: &mut Words, spec: &[u32], op: u32, a: u64, b: u64) -> Result<u64, Invalid> {
    let top = h.len();
    h.resize(top + 3 * spec.len() + 64, 0);
    loop {
        let v =
            ca_boundary::ffi::ca_projection(op, a as u32, b as u32, top as u32, spec, h).unwrap();
        if h[1] == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        crate::status(h[1] as u32)?;
        return Ok(v as u64);
    }
}
impl Descriptor<'_> {
    pub fn collection(&self, id: CollectionId) -> Result<&Collection<'_>, Invalid> {
        let i = call(&mut Words::new(8), &self.ca_spec(), 3, id.into(), 0)?;
        Ok(&self.collections[i as usize])
    }
    pub fn bound(&self, source: SourceId, id: CollectionId) -> Result<&Collection<'_>, Invalid> {
        let i = call(
            &mut Words::new(8),
            &self.ca_spec(),
            4,
            id.into(),
            source.into(),
        )?;
        Ok(&self.collections[i as usize])
    }
}
impl Raw for (u32, Value) {
    fn lower(&self, h: &mut Words) -> u64 {
        let v = self.1.lower(h);
        push(h, &[self.0.into(), v])
    }
    fn unpack(input: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        (
            h[v as usize] as u32,
            Value::unpack(input, h, h[v as usize + 1]),
        )
    }
}
impl Collection<'_> {
    pub(crate) fn spec(&self) -> Spec {
        Descriptor {
            sources: &[],
            collections: std::slice::from_ref(self),
        }
        .ca_spec()
    }
    fn operation(&self, op: u32, h: &mut Words, a: u64, b: u64) -> Result<u64, Invalid> {
        call(h, &self.spec(), op, a, b)
    }
    pub(super) fn slot(&self, number: u32) -> Result<usize, Invalid> {
        self.operation(5, &mut Words::new(8), number.into(), 0)
            .map(|i| i as usize)
    }
    pub fn key_ascending(&self) -> bool {
        self.operation(6, &mut Words::new(8), 0, 0).unwrap() != 0
    }
    pub fn check_origin_order(&self) -> Result<(), Invalid> {
        self.operation(7, &mut Words::new(8), 0, 0).map(drop)
    }
    pub fn position(&self, row: &Row) -> Result<Position, Invalid> {
        let mut h = Words::short();
        let r = row.lower(&mut h);
        let v = self.operation(8, &mut h, r, 0)?;
        Ok(Position::lift(&h, v))
    }
    pub fn check_set(&self, fields: &[(u32, Value)]) -> Result<(), Invalid> {
        let mut h = Words::short();
        let v = list(&mut h, fields);
        self.operation(9, &mut h, v, 0).map(drop)
    }
    pub fn merge(&self, row: &mut Row, fields: Vec<(u32, Value)>) -> Result<(), Invalid> {
        let mut h = Words::new(8);
        let r = row.lower(&mut h);
        let changes = fields.lower(&mut h);
        let result = self.operation(10, &mut h, r, changes);
        *row = Row::lift(&h, r);
        result.map(drop)
    }
    fn components(&self, op: u32, key: &[Value], arg: u64) -> Result<Vec<u8>, Invalid> {
        let mut h = Words::short();
        let a = list(&mut h, key);
        let v = self.operation(op, &mut h, a, arg)?;
        Ok(Vec::lift(&h, v))
    }
    pub fn key(&self, key: &[Value]) -> Result<Vec<u8>, Invalid> {
        self.components(11, key, 0)
    }
    pub fn key_with_limit(&self, key: &[Value], limit: usize) -> Result<Vec<u8>, Invalid> {
        self.components(12, key, u32::try_from(limit).unwrap_or(u32::MAX).into())
    }
    pub fn prefix_key(&self, prefix: &[Value]) -> Result<Vec<u8>, Invalid> {
        self.components(13, prefix, 0)
    }
    pub fn position_key(&self, position: &Position) -> Result<Vec<u8>, Invalid> {
        let mut h = Words::short();
        let p = position.lower(&mut h);
        let v = self.operation(14, &mut h, p, 0)?;
        Ok(Vec::lift(&h, v))
    }
    pub fn cut_key(&self, prefix: &[Value], cut: &Cut) -> Result<Vec<u8>, Invalid> {
        let mut h = Words::new(8);
        let p = list(&mut h, prefix);
        let c = cut.lower(&mut h);
        let v = self.operation(15, &mut h, p, c)?;
        Ok(Vec::lift(&h, v))
    }
    pub fn span(&self, span: &Span) -> Result<(), Invalid> {
        self.span_keys(span).map(drop)
    }
    pub(super) fn span_keys(&self, span: &Span) -> Result<(Vec<u8>, Vec<u8>), Invalid> {
        let mut h = Words::new(8);
        let p = span.lower(&mut h);
        let v = self.operation(16, &mut h, p, 0)? as usize;
        Ok((Vec::lift(&h, h[v]), Vec::lift(&h, h[v + 1])))
    }
}
impl Field {
    pub fn check(&self, value: &Value) -> Result<(), Invalid> {
        let mut h = Words::short();
        let f = push(
            &mut h,
            &[
                self.number.into(),
                self.scalar as u64 + 1,
                self.nullable as u64,
                self.apart.is_some() as u64,
            ],
        );
        let v = value.lower(&mut h);
        call(&mut h, &[], 2, f, v).map(drop)
    }
}
pub fn order_component(value: &Value) -> Result<Vec<u8>, Invalid> {
    let mut h = Words::short();
    let a = value.lower(&mut h);
    let v = call(&mut h, &[], 1, a, 0)?;
    Ok(Vec::lift(&h, v))
}
pub(super) fn escape(mut bytes: &[u8], mut push: impl FnMut(u8) -> Option<()>) -> Option<()> {
    let mut buf = [0; 514];
    loop {
        let (part, rest) = bytes.split_at(bytes.len().min(256));
        let n = ca_boundary::ffi::ca_escape_chunk(part, rest.is_empty(), &mut buf).unwrap();
        for &b in &buf[..n as usize] {
            push(b)?;
        }
        if rest.is_empty() {
            return Some(());
        }
        bytes = rest;
    }
}
