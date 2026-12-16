pub struct Folded<'f> {
    folding: &'f exact_forma::Folding,
    pub(crate) answers: Vec<u8>,
    pub(crate) head: u32,
    pub(crate) offsets: Vec<u32>,
    slots: Vec<u32>,
    indices: Vec<usize>,
}
impl<'f> Folded<'f> {
    /// Index this folding by declaration name and retain its checked values.
    pub fn new(folding: &'f exact_forma::Folding) -> Self {
        use exact_forma::{Length, Value};
        let mut input = cl_ffi::FormaInput::default();
        let design = &folding.design;
        input.row(1, 1, 1, &design.name, "", 0);
        for (kind, rows) in [(4, &design.tokens), (5, &design.icons)] {
            for t in rows {
                input.row(
                    kind,
                    t.name.line,
                    t.name.col,
                    &t.name.value,
                    &t.value.value,
                    t.value.col,
                );
            }
        }
        let mut fields = Vec::new();
        let mut meta = Vec::new();
        let mut indices = Vec::new();
        for (i, t) in folding.tokens.iter().enumerate() {
            for (tuple, value) in t.values.iter().enumerate() {
                let (variant, number) = match value {
                    Value::Inherited(_) => (0, 0.0),
                    Value::Color(_) => (1, 0.0),
                    Value::Length(Length::Px(n) | Length::Em(n) | Length::Rem(n)) => (2, *n),
                    Value::Length(_) => (2, 0.0),
                    Value::Number(n) => (3, *n),
                    Value::Shadow(_) => (4, 0.0),
                    Value::Duration(n) => (5, *n),
                    Value::Easing(_) => (6, 0.0),
                    Value::Type(_) => (7, 0.0),
                    Value::Family(_) => (8, 0.0),
                };
                let bits = number.to_bits();
                indices.push(i);
                fields.extend(cl_ffi::pairs(
                    [(t.name.as_str(), value.css().as_str())].into_iter(),
                ));
                meta.extend([
                    t.kind as u32,
                    tuple.try_into().unwrap(),
                    variant,
                    bits as u32,
                    (bits >> 32) as u32,
                ]);
            }
        }
        for (i, t) in folding.icons.iter().enumerate() {
            indices.push(i);
            let present = t.sf.is_some() as u32
                | ((t.material.is_some() as u32) << 1)
                | ((t.svg.is_some() as u32) << 2);
            fields.extend(cl_ffi::pairs(
                [
                    (t.name.as_str(), t.sf.as_deref().unwrap_or("")),
                    (
                        t.material.as_deref().unwrap_or(""),
                        t.svg.as_deref().unwrap_or(""),
                    ),
                ]
                .into_iter(),
            ));
            meta.extend([9, 0, present, 0, 0]);
        }
        let mut data = vec![0; input.0.len() * 3 + 16];
        let mut rows = vec![0; data.len()];
        let mut answers = vec![0; 24 + fields.len() + indices.len() * 24];
        let mut offsets = vec![0; indices.len()];
        let mut slots = vec![0; 2 + 3 * indices.len()];
        let head = cl_ffi::cl_params_checked(
            &input.0,
            &fields,
            &meta,
            folding.tuples.try_into().unwrap(),
            &mut data,
            &mut rows,
            &mut answers,
            &mut offsets,
            &mut slots,
        )
        .unwrap();
        assert_ne!(head, 0);
        Self {
            folding,
            answers,
            head,
            offsets,
            slots,
            indices,
        }
    }
    pub(crate) fn pick(&self, name: &str, icon: bool) -> Option<usize> {
        let row =
            cl_ffi::cl_params_pick(&self.answers, self.head, &self.slots, name.as_bytes(), icon)
                .unwrap();
        (row != u32::MAX).then(|| self.indices[row as usize])
    }
    fn token(&self, name: &str) -> Option<&'f exact_forma::Checked> {
        self.pick(name, false).map(|i| &self.folding.tokens[i])
    }
}

fn folded_sites(
    params: &[ParamToken],
    overrides: &[(String, Span)],
    written: Option<Span>,
) -> Vec<(Span, bool)> {
    let mut names = Vec::new();
    let mut spans = Vec::new();
    let mut row = |key: &str, span: Span| {
        let at = names.len();
        let id = spans.len();
        spans.push(span);
        names.extend_from_slice(key.as_bytes());
        [at, key.len(), id].map(|n| u32::try_from(n).unwrap())
    };
    let set: Vec<_> = overrides.iter().flat_map(|(k, s)| row(k, *s)).collect();
    let keys: Vec<_> = params
        .iter()
        .flat_map(|t| row(&t.token, t.param.default_span))
        .collect();
    let source = written.map_or(u32::MAX, |s| row("", s)[2]);
    let mut index = vec![0; 4 * overrides.len() + 2];
    let mut result = vec![0; params.len()];
    assert!(cl_ffi::cl_params_sites(&names, &set, &keys, source, &mut index, &mut result).unwrap());
    result
        .into_iter()
        .map(|n| (spans[n as u32 as usize], n >> 32 != 0))
        .collect()
}
