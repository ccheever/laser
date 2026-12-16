struct Tree {
    tokens: Vec<Token>,
    tags: Vec<u8>,
    pool: String,
    ends: Vec<u32>,
    rows: Vec<u32>,
    at: usize,
    short: usize,
}

impl Tree {
    fn read(tokens: Vec<Token>, single: bool, seeds: Seeds) -> Option<Self> {
        u32::try_from(tokens.len()).ok()?;
        let capacity = tokens.len().saturating_mul(10).saturating_add(3).min(u32::MAX as usize);
        let mut tags = Vec::with_capacity(tokens.len());
        let mut ends = Vec::with_capacity(tokens.len());
        let mut pool = String::new();
        for t in &tokens {
            tags.push(match &t.tok {
                Tok::Word(s) => {
                    pool.push_str(s);
                    1
                }
                Tok::Str(s) => {
                    pool.push_str(s);
                    2
                }
                Tok::Nl => 3,
                Tok::Indent => 4,
                Tok::Dedent => 5,
                Tok::End => 6,
                Tok::Punct(c) => {
                    pool.push(*c);
                    u8::try_from(*c).ok()?
                }
            });
            ends.push(u32::try_from(pool.len()).ok()?);
        }
        let flags = [
            Seed::NamesUnchecked,
            Seed::SegmentsUnbounded,
            Seed::ValueNestingUnchecked,
            Seed::EntityNestingUnchecked,
        ]
        .into_iter()
        .enumerate()
        .fold(0, |mask, (i, seed)| mask | ((seeds.has(seed) as u32) << i));
        let mut rows = vec![0; capacity];
        let result =
            st_k::st_parse(&tags, pool.as_bytes(), &ends, flags, single, &mut rows).ok()?;
        if result != 0 {
            return None;
        }
        rows.truncate(rows[0] as usize);
        Some(Self {
            tokens,
            tags,
            pool,
            ends,
            rows,
            at: 3,
            short: seeds.has(Seed::SpanShort) as usize,
        })
    }

    fn text(&self, a: u32, b: u32) -> &str {
        let offset = |i: u32| {
            if i == 0 {
                0
            } else {
                self.ends[i as usize - 1] as usize
            }
        };
        &self.pool[offset(a)..offset(b)]
    }
    fn name(&self, a: u32, b: u32) -> Name {
        Name {
            at: self.tokens[a as usize].at,
            text: self.text(a, b).into(),
        }
    }
    fn row(&mut self) -> [u32; 5] {
        self.at += 5;
        self.rows[self.at - 5..self.at].try_into().unwrap()
    }
    fn value(&mut self) -> Value {
        let [kind, a, b, _, end] = self.row();
        let at = self.tokens[a as usize].at;
        // Loan each endpoint relative to a byte base. Keep the last
        // byte in the end window so K can apply the short-span seed.
        let first = self.tokens[a as usize].span.0;
        let past = self.tokens[b as usize - 1].span.1;
        let lo = first.saturating_sub(u32::MAX as usize);
        let hi = past.saturating_sub(u32::MAX as usize);
        let bounds = st_k::st_span((first-lo) as u32, (past-hi) as u32, self.short != 0).unwrap();
        let span = (lo + bounds as u32 as usize, hi + (bounds >> 32) as usize);
        let v = match kind {
            10 => V::Word(self.text(a, b).into()),
            11 => V::Str(self.text(a, b).into()),
            12 => V::Neg(self.text(a + 1, b).into()),
            13 => V::Color(self.text(a + 1, b).into()),
            14 => V::Param(self.text(a + 1, b).into()),
            15 => V::Ref((b > a + 1).then(|| self.text(a + 1, b).into())),
            16 | 17 => {
                let mut items = vec![];
                while self.at < end as usize {
                    items.push(self.value())
                }
                if kind == 16 {
                    V::Tuple(items)
                } else {
                    V::List(items)
                }
            }
            18 => {
                let mut fields = vec![];
                while self.at < end as usize {
                    let key = self.rows[self.at + 3];
                    fields.push((self.name(key, key + 1), self.value()));
                }
                V::Record(fields)
            }
            19 => V::Call(self.text(a, a + 1).into(), Box::new(self.value())),
            _ => unreachable!("value tag {kind}"),
        };
        Value { at, span, v }
    }

    fn parts(&mut self, faults: &mut Vec<(Pos, Fault)>) -> Vec<Part> {
        let mut parts = Vec::<Part>::new();
        let mut entities = Vec::<Entity>::new();
        while self.at < self.rows.len() {
            let [kind, a, b, c, d] = self.row();
            let item = match kind {
                0 => match entities.pop() {
                    Some(e) => Item::Entity(e),
                    None => continue,
                },
                1..=4 => {
                    let name = self.name(a, b);
                    let kind = match kind {
                        1 => Kind::Scene,
                        2 => Kind::Prefab((c != u32::MAX).then(|| self.name(c, d))),
                        3 => Kind::Table(name.clone()),
                        _ => Kind::Looks(name.clone()),
                    };
                    parts.push(Part {
                        kind,
                        name,
                        items: vec![],
                        rows: vec![],
                    });
                    continue;
                }
                5 => {
                    entities.push(Entity {
                        at: self.tokens[a as usize].at,
                        key: (c != u32::MAX).then(|| self.name(c, c + 1)),
                        components: vec![],
                        children: vec![],
                    });
                    continue;
                }
                6 => Item::Use(Use {
                    name: self.name(a, a + 1),
                    key: self.name(b, b + 1),
                    record: (c != 0).then(|| self.value()),
                }),
                7 => {
                    entities
                        .last_mut()
                        .unwrap()
                        .components
                        .push((self.name(a, b), (c != 0).then(|| self.value())));
                    continue;
                }
                8 => {
                    parts
                        .last_mut()
                        .unwrap()
                        .rows
                        .push((self.name(a, b), self.value()));
                    continue;
                }
                _ => {
                    let code = (kind & 255) - 100;
                    let id = match code {
                        4 => "K-ref",
                        17 => "K-reserved",
                        _ => "K-syntax",
                    };
                    let found = self.text(a, if code == 27 { b } else { a + 1 });
                    let name = self.text(c, d);
                    let mut dst = vec![0; 512 + found.len() + name.len()];
                    let n = st_k::st_grammar_fault(
                        kind,
                        self.tags[a as usize],
                        found.as_bytes(),
                        name.as_bytes(),
                        &mut dst,
                    )
                    .unwrap();
                    let mut fields = std::str::from_utf8(&dst[..n as usize]).unwrap().split('\0');
                    let mut next = || fields.next().unwrap().to_owned();
                    let fault = Fault {
                        id,
                        message: next(),
                        expected: next(),
                        fix: next(),
                        at: next(),
                        nearest: None,
                    };
                    faults.push((self.tokens[a as usize].at, fault));
                    continue;
                }
            };
            match entities.last_mut() {
                Some(e) => e.children.push(item),
                None => parts.last_mut().unwrap().items.push(item),
            }
        }
        parts
    }
}

pub(crate) fn parsed_value(text: &str) -> Option<Value> {
    let mut faults = vec![];
    let tokens = crate::lex::lex(text, &mut faults, Seeds::default());
    let mut t = Tree::read(tokens, true, Seeds::default())?;
    let v = t.value();
    st_k::st_alone(
        v.span.0.try_into().ok()?,
        v.span.1.try_into().ok()?,
        text.len().try_into().ok()?,
        !faults.is_empty(),
    )
    .unwrap()
    .then_some(v)
}

pub fn parse(tokens: Vec<Token>, faults: &mut Vec<(Pos, Fault)>, seeds: Seeds) -> (Vec<Part>, u64) {
    let Some(mut t) = Tree::read(tokens, false, seeds) else {
        faults.push((Pos { line: 1, col: 1 }, Fault::syntax("an unavailable parse result", "check the input size and available memory")));
        return (vec![], 0);
    };
    (t.parts(faults), t.rows[1] as u64 | (t.rows[2] as u64) << 32)
}

pub(crate) fn place(tokens: Vec<Token>, path: &str, seeds: Seeds, out: &mut [u32; 3]) -> u32 {
    let Some(t) = Tree::read(tokens, false, seeds) else { return 7; };
    let mut spans = Vec::new();
    for token in &t.tokens {
        let (Ok(a), Ok(b)) = (u32::try_from(token.span.0), u32::try_from(token.span.1)) else { return 7; };
        spans.extend([a,b]);
    }
    st_k::st_locate(
        path.as_bytes(),
        t.pool.as_bytes(),
        &t.ends,
        &t.rows,
        &spans,
        seeds.has(Seed::FieldAnywhere),
        seeds.has(Seed::InsertBare),
        t.short != 0,
        out,
    )
    .unwrap_or(7)
}

pub(crate) fn tuning(
    tokens: Vec<Token>,
    headers: bool,
    mut send: impl FnMut(u32, String, Option<(String, Value)>),
) {
    let Some(mut t) = Tree::read(tokens, false, Seeds::default()) else { return; };
    let mut cursor = [0; 3];
    loop {
        let tag = st_k::st_tuning(&t.rows, headers, &mut cursor).unwrap();
        if tag == 0 {
            break;
        }
        let h = cursor[1] as usize;
        let ty = t.text(t.rows[h + 1], t.rows[h + 2]).to_owned();
        let row = if headers {
            None
        } else {
            let at = cursor[2] as usize;
            let name = t.text(t.rows[at + 1], t.rows[at + 2]).to_owned();
            t.at = at + 5;
            Some((name, t.value()))
        };
        send(tag, ty, row);
    }
}
