// Opaque native payloads remain available to expression and style consumers.
// Declaration visibility, reference kinds, indices and child frames come
// from the component directory. Each loan has a fresh generation-one arena.
struct ComponentScope {
    native: contract_types::Scope,
    component: u32,
    names: Vec<String>,
    values: Vec<contract_types::Ty>,
    roots: Vec<usize>,
    types: Vec<u32>,
    directory: [u32; 4],
    scopes: Vec<u32>,
    bindings: Vec<u32>,
    params: Vec<Vec<u32>>,
    queries: Vec<(u32, u32)>,
    builtins: [u32; 5],
}

impl ComponentScope {
    fn new(
        all: &contract_types::Types,
        c: &Component,
        ct: &contract_types::ComponentTypes,
        exprs: &[&Expr],
    ) -> Self {
        use contract_syntax::{EXACT_RM_RESOURCE, EXACT_RM_SHAPE};
        use contract_types::Ty;
        let mut words = vec![];
        let mut book = Occurrences::default();
        let mut word = |name: &str| {
            words.push(name.to_owned());
            book.add(name.as_bytes())
        };
        let component = word(&c.name);
        let mut values = vec![
            Ty::Number,
            Ty::String,
            Ty::Bool,
            Ty::Option(Box::new(Ty::Unknown)),
            Ty::Unknown,
        ];
        let mut rows = vec![];
        let mut declaration = |name: Option<&str>, ty: Ty| {
            rows.extend([name.map(&mut word).unwrap_or(u32::MAX), values.len() as u32]);
            values.push(ty);
        };
        let counts = [
            c.props.len() + c.injects.len(),
            c.states.len(),
            c.derives.len(),
            c.resources.len(),
            c.mutations.len(),
            c.actions.len(),
        ]
        .map(|n| n.try_into().unwrap());
        for (i, p) in c.props.iter().chain(&c.injects).enumerate() {
            declaration(Some(&p.name), ct.props[i].clone());
        }
        for (i, s) in c.states.iter().enumerate() {
            declaration(Some(&s.name), ct.slots[i].clone());
        }
        for (i, d) in c.derives.iter().enumerate() {
            declaration(Some(&d.name), ct.derives[i].clone());
        }
        for (i, r) in c.resources.iter().enumerate() {
            declaration(Some(&r.name), ct.resources[i].clone());
        }
        for (i, m) in c.mutations.iter().enumerate() {
            declaration(Some(&m.name), Ty::Option(Box::new(ct.mutations[i].clone())));
        }
        declaration(
            all.shapes
                .map
                .contains_key(EXACT_RM_SHAPE)
                .then_some(EXACT_RM_RESOURCE),
            Ty::Record(EXACT_RM_SHAPE.into()),
        );
        declaration(
            all.shapes
                .route_slot
                .as_deref()
                .filter(|_| all.shapes.route_components.contains(&c.name)),
            Ty::Record("Router".into()),
        );
        for (i, a) in c.actions.iter().enumerate() {
            declaration(Some(&a.name), Ty::Action(Some(ct.actions[i].clone())));
        }
        let mut params = vec![];
        for (i, a) in c.actions.iter().enumerate() {
            let mut fields = vec![];
            for (j, p) in a.params.iter().enumerate() {
                fields.extend([word(&p.name), 0, 0, values.len() as u32]);
                values.push(ct.actions[i][j].clone());
            }
            params.push(fields);
        }
        let mut queries: Vec<_> = exprs
            .iter()
            .map(|e| match e {
                Expr::Number(..) => (1, u32::MAX),
                Expr::Str(..) => (2, u32::MAX),
                Expr::Bool(..) => (3, u32::MAX),
                Expr::None(..) => (4, u32::MAX),
                Expr::Hole(..) => (5, u32::MAX),
                Expr::Ident(n, at) if !all.shapes.lower_collection_read(*at) => (6, word(n)),
                _ => (0, u32::MAX),
            })
            .collect();
        let (ids, reps) = book.resolve(false);
        let component = ids[component as usize];
        let names = reps.iter().map(|&i| words[i as usize].clone()).collect();
        let (facts, types) = checked_values(&values);
        let builtins = std::array::from_fn(|i| facts[i][0]);
        let roots = Self::payloads(&facts, &types);
        let translate = |n: &mut u32| {
            if *n != u32::MAX {
                *n = ids[*n as usize]
            }
        };
        for pair in rows.chunks_exact_mut(2) {
            translate(&mut pair[0]);
            pair[1] = facts[pair[1] as usize][0];
        }
        for p in &mut params {
            for field in p.chunks_exact_mut(4) {
                translate(&mut field[0]);
                field[3] = facts[field[3] as usize][0];
            }
        }
        for (_, n) in &mut queries {
            translate(n);
        }
        let mut directory = [0; 4];
        let mut scopes = vec![0; 11 + 4 * params.len()];
        let mut bindings = vec![0; 2 * rows.len() + params.iter().map(Vec::len).sum::<usize>()];
        assert_eq!(
            cl_ffi::ffi::cl_components_scope(
                1,
                component,
                &types,
                &counts,
                &rows,
                &mut directory,
                &mut scopes,
                &mut bindings
            )
            .unwrap(),
            1
        );
        let mut loan = Self {
            native: contract_types::Scope::lower_metadata(c),
            component,
            names,
            values,
            roots,
            types,
            directory,
            scopes,
            bindings,
            params,
            queries,
            builtins,
        };
        loan.native.push(loan.frame(0));
        loan
    }
    fn payloads(facts: &[[u32; 2]], types: &[u32]) -> Vec<usize> {
        let mut roots = vec![usize::MAX; types[1] as usize];
        for (i, f) in facts.iter().enumerate() {
            roots[f[0] as usize] = i;
        }
        roots
    }
    fn ty(&self, id: u32) -> &contract_types::Ty {
        &self.values[self.roots[id as usize]]
    }
    fn frame(&self, first: u32) -> Vec<(String, contract_types::Ref, contract_types::Ty)> {
        use contract_types::Ref;
        self.bindings[4 * first as usize..4 * self.scopes[2] as usize]
            .chunks_exact(4)
            .map(|r| {
                let index = r[2];
                let reference = match r[1] {
                    0 => Ref::Slot(index),
                    1 => Ref::Derive(index),
                    2 => Ref::Resource(index),
                    3 => Ref::Mutation(index),
                    4 => Ref::Action(index),
                    5 => Ref::Prop(index),
                    6 => Ref::Param(index),
                    _ => unreachable!(),
                };
                (
                    self.names[r[0] as usize].clone(),
                    reference,
                    self.ty(r[3]).clone(),
                )
            })
            .collect()
    }
    fn action(&mut self, index: usize) -> Option<contract_types::Scope> {
        let first = self.scopes[2];
        let child = cl_ffi::ffi::cl_components_params(
            1,
            self.component,
            &self.directory,
            &self.types,
            &mut self.scopes,
            &mut self.bindings,
            &mut self.params[index],
        )
        .unwrap();
        if child == u32::MAX - 3 {
            return None;
        }
        assert_eq!(child, self.scopes[1] - 1);
        let mut inner = self.native.clone();
        inner.push(self.frame(first));
        Some(inner)
    }

    fn query(&self, i: usize, reply: &[u32]) -> Option<u32> {
        let (kind, name) = self.queries[i];
        let mut out = [u32::MAX];
        match cl_ffi::ffi::cl_components_infer(
            1,
            self.component,
            1,
            i.try_into().unwrap(),
            kind,
            name,
            &self.directory,
            &self.scopes,
            &self.bindings,
            &self.types,
            &self.builtins,
            reply,
            &mut out,
        )
        .unwrap()
        {
            1 => None,
            2 | 3 => Some(out[0]),
            other => panic!("invalid component check {other}"),
        }
    }
    fn infer(
        &mut self,
        exprs: &[&Expr],
        shapes: &contract_types::Shapes,
    ) -> Vec<contract_types::Ty> {
        let mut answers = vec![];
        let mut pending = vec![];
        for (i, e) in exprs.iter().enumerate() {
            let mut answer = self.query(i, &[]);
            if self.queries[i].0 == 6
                && answer.is_some_and(|id| shapes.bounded(self.ty(id), e.span()).is_err())
            {
                self.queries[i] = (0, u32::MAX);
                answer = self.query(i, &[1, 1, i as u32, u32::MAX - 1]);
            }
            if answer.is_none() {
                let root = contract_types::infer(e, &self.native, shapes)
                    .ok()
                    .map(|ty| {
                        self.values.push(ty);
                        self.values.len() - 1
                    });
                pending.push((i, root));
            }
            answers.push(answer);
        }
        if !pending.is_empty() {
            // Append all returned types together, retaining the original
            // postorder prefix and canonical IDs used by existing frames.
            let (facts, types) = checked_values(&self.values);
            let end = 3 + 4 * self.types[1] as usize;
            assert_eq!(&types[3..end], &self.types[3..end]);
            self.roots = Self::payloads(&facts, &types);
            self.types = types;
            for (i, root) in pending {
                let ty = root.map_or(u32::MAX - 1, |index| facts[index][0]);
                answers[i] = self.query(i, &[1, 1, i as u32, ty]);
            }
        }
        answers
            .into_iter()
            .map(|a| self.ty(a.unwrap()).clone())
            .collect()
    }
}
