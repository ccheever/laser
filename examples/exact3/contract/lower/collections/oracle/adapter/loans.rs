// Handles in this loan index the original Ty values. Edges and spelling
// ordinals are stored separately, as in the shared inferred-type reader.
pub(super) struct TypeLoan<'a> {
    pub(super) rows: Vec<u32>,
    edges: Vec<u32>,
    pub(super) text: Vec<&'a str>,
}

impl<'a> TypeLoan<'a> {
    pub(super) fn new(generation: u32) -> Self {
        Self {
            rows: vec![generation, 0, 0],
            edges: vec![],
            text: vec![],
        }
    }
    fn spelling(&mut self, s: &'a str) -> u32 {
        self.text.push(s);
        word(self.text.len() - 1)
    }
    pub(super) fn add(&mut self, t: &'a Ty) -> u32 {
        use contract_syntax::IdCarrier;
        let row = match t {
            Ty::Enum(items) => {
                let start = word(self.edges.len());
                for item in items {
                    let k = self.spelling(item);
                    self.edges.push(k);
                }
                [0, start, word(items.len()), 0]
            }
            Ty::Id(s, c) => [1, self.spelling(s), 0, u32::from(*c == IdCarrier::Number)],
            Ty::TaggedEnum(s) => [2, self.spelling(s), 0, 0],
            Ty::Number => [3, 0, 0, 0],
            Ty::String => [4, 0, 0, 0],
            Ty::Bool => [5, 0, 0, 0],
            Ty::Unit => [6, 0, 0, 0],
            Ty::Option(item) => [7, self.add(item), 0, 0],
            Ty::List(item) => [8, self.add(item), 0, 0],
            Ty::BoundedList(item, n) => [9, self.add(item), 0, *n],
            Ty::Record(s) => [10, self.spelling(s), 0, 0],
            Ty::Action(None) => [11, u32::MAX, 0, 0],
            Ty::Action(Some(items)) => {
                let ids: Vec<_> = items.iter().map(|x| self.add(x)).collect();
                let start = word(self.edges.len());
                self.edges.extend(ids);
                [11, start, word(items.len()), 0]
            }
            Ty::Unknown => [12, 0, 0, 0],
        };
        let id = self.rows[1];
        self.rows.extend(row);
        self.rows[1] += 1;
        self.rows[2] = word(self.edges.len());
        id
    }
}

fn collection_key(generation: u32, t: &Ty, list: bool) -> u32 {
    let mut loan = TypeLoan::new(generation);
    let id = loan.add(t);
    let result = k::cl_col_key(&loan.rows, generation, id, list).unwrap();
    assert!((1..=6).contains(&result));
    result - 1
}

fn collection_lookup<'a>(
    generation: u32,
    scope: &'a Scope,
    name: &str,
) -> Option<(u32, u32, &'a Ty)> {
    use contract_types::Ref;
    let mut frames = vec![];
    let mut names = vec![];
    let mut types = vec![];
    let mut spellings = vec![];
    for (region, frame) in scope.collection_frames() {
        for (s, r, t) in frame {
            let (kind, i) = match *r {
                Ref::Slot(i) => (0, i),
                Ref::Derive(i) => (1, i),
                Ref::Resource(i) => (2, i),
                Ref::Mutation(i) => (3, i),
                Ref::Action(i) => (4, i),
                Ref::Prop(i) => (5, i),
                Ref::Param(i) => (6, i),
                Ref::Item(i) => (7, i),
                Ref::Index(i) => (8, i),
                Ref::Bound(i) => (9, i),
                Ref::Local(i) => (10, i),
            };
            names.extend([0, kind, i]);
            spellings.push(Some(s.as_str()));
            types.push(t);
        }
        frames.extend([u32::from(region), word(types.len())]);
    }
    spellings.push(Some(name));
    let ids = super::origin::symbols(spellings);
    for (row, &id) in names.chunks_exact_mut(3).zip(&ids) {
        row[0] = id;
    }
    let mut dst = [u32::MAX; 3];
    let status = k::cl_col_lookup(
        generation,
        *ids.last().unwrap(),
        &frames,
        &names,
        &mut vec![0; 7 + frames.len() * 2],
        &mut vec![0; types.len() * 4],
        &mut dst,
    )
    .unwrap();
    match status {
        1 => Some((dst[0], dst[1], types[dst[2] as usize])),
        2 => None,
        _ => panic!("invalid lexical projection"),
    }
}

pub(super) fn collection_shape<'a>(
    generation: u32,
    entity: &str,
    fields: &'a [(String, Ty)],
    query: Option<&str>,
) -> Option<(Vec<u32>, TypeLoan<'a>)> {
    let mut loan = TypeLoan::new(generation);
    let ids: Vec<_> = fields.iter().map(|(_, ty)| loan.add(ty)).collect();
    let symbols = super::origin::symbols(
        std::iter::once(Some(entity))
            .chain(fields.iter().map(|(name, _)| Some(name.as_str())))
            .chain([query]),
    );
    let names = &symbols[1..1 + fields.len()];
    let queries = if query.is_some() {
        &symbols[1 + fields.len()..]
    } else {
        names
    };
    let mut dst = vec![0; queries.len() * 3];
    let count = k::cl_col_shape(
        generation,
        symbols[0],
        names,
        &ids,
        &loan.rows,
        queries,
        &mut vec![0; fields.len() * 2],
        &mut dst,
    )
    .unwrap();
    if count == 0 {
        return None;
    }
    assert_eq!(count, word(queries.len()) + 1);
    Some((dst, loan))
}

fn collection_row_key(
    generation: u32,
    key: &Expr,
    scope: &Scope,
    shapes: &contract_types::Shapes,
) -> Option<Ty> {
    // A write result has a distinct lookup and an authored-site check.
    if let Expr::Member(obj, field, _) = key {
        if let Expr::Ident(name, _) = obj.as_ref() {
            if let Some((7, 0, Ty::Record(entity))) = collection_lookup(generation, scope, name) {
                if shapes.write_id_site(key).is_none() {
                    let members = shapes.map.get(entity)?;
                    let (result, _) = collection_shape(generation, entity, members, Some(field))?;
                    return Some(members[result[0] as usize].1.clone());
                }
            }
        }
    }
    contract_types::infer(key, scope, shapes).ok()
}
