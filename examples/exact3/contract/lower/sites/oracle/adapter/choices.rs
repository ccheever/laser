// Borrow the result tree in postorder. Lexical payloads remain on the
// original syntax nodes and survive the round trip, including Span IDs.
struct Tree<'a> {
    values: Vec<&'a Expr>,
    words: Vec<u64>,
}
impl<'a> Tree<'a> {
    fn new(value: &'a Expr) -> Self {
        let mut values = vec![];
        let mut words = vec![];
        let mut stack = vec![(value, false)];
        while let Some((e, visited)) = stack.pop() {
            if !visited {
                stack.push((e, true));
                match e {
                    Expr::Ternary(_, a, b, _)
                    | Expr::Match {
                        some: a, none: b, ..
                    } => {
                        stack.push((b, false));
                        stack.push((a, false));
                    }
                    Expr::Let { body, .. } => stack.push((body, false)),
                    _ => {}
                }
                continue;
            }
            let row = match e {
                Expr::None(_) => [1, 0],
                Expr::Number(n, _) => [2, n.to_bits()],
                Expr::Ternary(..) => [3, 0],
                Expr::Match { .. } => [4, 0],
                Expr::Let { .. } => [5, 0],
                _ => [0, 0],
            };
            values.push(e);
            words.extend(row);
        }
        Self { values, words }
    }
    fn decode(&self, operations: &[u64], span: Option<Span>) -> Expr {
        let mut stack = Vec::<Expr>::new();
        for (row, &e) in operations.chunks_exact(2).zip(&self.values) {
            let next = match (row[0], e) {
                (0, _) | (1, _) => e.clone(),
                (2, _) => Expr::Number(f64::from_bits(row[1]), span.unwrap_or_else(|| e.span())),
                (3, Expr::Ternary(c, _, _, s)) => {
                    let b = stack.pop().unwrap();
                    Expr::Ternary(c.clone(), Box::new(stack.pop().unwrap()), Box::new(b), *s)
                }
                (
                    4,
                    Expr::Match {
                        subject, var, span, ..
                    },
                ) => {
                    let none = Box::new(stack.pop().unwrap());
                    Expr::Match {
                        subject: subject.clone(),
                        var: var.clone(),
                        some: Box::new(stack.pop().unwrap()),
                        none,
                        span: *span,
                    }
                }
                (
                    5,
                    Expr::Let {
                        name, value, span, ..
                    },
                ) => Expr::Let {
                    name: name.clone(),
                    value: value.clone(),
                    body: Box::new(stack.pop().unwrap()),
                    span: *span,
                },
                (6, _) => Expr::Bool(row[1] != 0, span.unwrap()),
                _ => unreachable!(),
            };
            stack.push(next);
        }
        stack.pop().unwrap()
    }
}
impl Choice {
    pub fn unwritten(span: Span) -> Self {
        let mut row = [0; 4];
        assert_eq!(cl_ffi::cl_selection_unwritten(0, &mut row).unwrap(), 0);
        assert_eq!(row[1], 1);
        Self {
            candidates: vec![span; row[0] as usize],
            value: Expr::None([span][row[2] as usize]),
            inputs: Vec::with_capacity(row[3] as usize),
        }
    }
    pub fn row(value: &Expr, span: Span) -> Self {
        let tree = Tree::new(value);
        let mut dst = vec![0; tree.words.len()];
        let mut candidates = [0];
        assert_eq!(
            cl_ffi::cl_selection_row(&tree.words, 0, &mut dst, &mut candidates).unwrap(),
            0
        );
        Self {
            candidates: vec![[span][candidates[0] as usize]],
            value: tree.decode(&dst, Some(span)),
            inputs: vec![],
        }
    }
    pub fn choose(
        condition: Expr,
        yes: Self,
        no: Self,
        name: Option<&'static str>,
        attribute: Option<Span>,
    ) -> Result<Self, LowerError> {
        let tree = Tree::new(&no.value);
        let mut dst = vec![0; tree.words.len()];
        let split = yes.candidates.len();
        let spans: Vec<_> = yes.candidates.into_iter().chain(no.candidates).collect();
        let ids: Vec<_> =
            (0..u32::try_from(spans.len()).expect("projection exceeds u32")).collect();
        let inputs_split = yes.inputs.len();
        let mut conditions: Vec<_> = yes.inputs.into_iter().chain(no.inputs).collect();
        let refs: Vec<_> =
            (0..u32::try_from(conditions.len()).expect("projection exceeds u32")).collect();
        let mut candidates = vec![0; ids.len()];
        let mut inputs = vec![0; refs.len() + 1];
        assert_eq!(
            cl_ffi::cl_selection_choose(
                &ids[..split],
                &ids[split..],
                &refs[..inputs_split],
                &refs[inputs_split..],
                u32::try_from(refs.len()).expect("projection exceeds u32"),
                &tree.words,
                &mut candidates,
                &mut inputs,
                &mut dst
            )
            .unwrap(),
            0
        );
        let value = crate::states::choose(
            condition.clone(),
            yes.value,
            tree.decode(&dst, None),
            condition.span(),
        )?;
        conditions.push(Input {
            name,
            condition,
            attribute,
        });
        Ok(Self {
            candidates: candidates.iter().map(|&i| spans[i as usize]).collect(),
            value,
            inputs: inputs
                .iter()
                .map(|&i| conditions[i as usize].clone())
                .collect(),
        })
    }
}
impl<'a> Lowerer<'a> {
    pub(crate) fn selection_program(
        &mut self,
        plan: &Plan,
        file: &'a File,
    ) -> Result<(), LowerError> {
        let pending = self.sites.as_ref().map_or(0, |s| {
            u32::try_from(s.pending.len()).expect("projection exceeds u32")
        });
        let mapped = self.sites.is_some();
        let request =
            |done, phase| cl_ffi::cl_selection_program(mapped, pending, done, phase).unwrap();
        let first = request(0, 0);
        if let Ok(path) = std::env::var("CL_SELECTION_TRACE") {
            if !std::path::Path::new(&path).exists() {
                std::fs::write(path, "cl_selection_program").unwrap();
            }
        }
        if first == 0 {
            return Ok(());
        }
        let mut rows = std::mem::take(&mut self.sites.as_mut().unwrap().pending).into_iter();
        self.b = PlanBuilder::from_plan(plan.clone());
        let index = Authored::new(file);
        let mut selections = vec![];
        loop {
            let done = u32::try_from(selections.len()).expect("projection exceeds u32");
            match request(done, 1) {
                2 => {
                    let p = rows.next().unwrap();
                    match self.in_declaration(p.def, |l| l.selection(p, &index)) {
                        Ok(row) => selections.push(row),
                        Err(error) => {
                            assert_eq!(request(done, 4), 6);
                            return Err(error);
                        }
                    }
                }
                3 => break,
                _ => unreachable!(),
            }
        }
        let result = std::mem::take(&mut self.b).finish();
        match (request(pending, if result.is_ok() { 2 } else { 3 }), result) {
            (4, Ok(program)) => {
                let sites = self.sites.as_mut().unwrap();
                #[cfg(test)]
                {
                    sites.authored_attribute_entries = self
                        .authored_choices
                        .as_ref()
                        .unwrap_or(&index)
                        .indexed_count();
                }
                sites.selections = selections;
                sites.selection_program = Some(program);
                Ok(())
            }
            (5, Err(e)) => Err(LowerError {
                id: "lower-selection",
                message: e.to_string(),
                span: self.root.span,
            }),
            _ => unreachable!(),
        }
    }

    fn selection(&mut self, p: Pending, authored: &Authored<'a>) -> Result<Selection, LowerError> {
        let compile = |l: &mut Self, e: &Expr| -> Result<Code, LowerError> {
            let mut asm = Asm::new();
            let mut locals = p.locals;
            expr::compile(l, &mut asm, e, &p.scope, &mut locals)?;
            Ok(l.b.code(asm))
        };
        let mut winner = None;
        let mut guards = vec![];
        let mut inputs = vec![];
        let tree = Tree::new(&p.choice.value);
        let mut dst = vec![0; tree.words.len()];
        for cursor in 0..=u32::MAX {
            let op = cl_ffi::cl_selection_step(
                u32::try_from(p.choice.candidates.len()).expect("projection exceeds u32"),
                u32::try_from(p.choice.inputs.len()).expect("projection exceeds u32"),
                cursor,
            )
            .unwrap();
            let i = u32::try_from(op & u64::from(u32::MAX)).unwrap();
            match op >> 32 {
                0 => break,
                1 => winner = Some(compile(self, &p.choice.value)?),
                2 => {
                    assert_eq!(
                        cl_ffi::cl_selection_guard(&tree.words, i, &mut dst).unwrap(),
                        0
                    );
                    let guard = tree.decode(&dst, Some(self.root.span));
                    guards.push(compile(self, &guard)?);
                }
                3 => {
                    let input = &p.choice.inputs[i as usize];
                    let range = input.attribute.and_then(|s| {
                        self.authored_choices
                            .as_ref()
                            .unwrap_or(authored)
                            .get(s)?
                            .condition_range()
                    });
                    let s = input.condition.span();
                    let extent = self.sites.as_ref().unwrap().extents.get(&s).copied();
                    let spans = [range.map(|x| x.0), range.map(|x| x.1), Some(s), extent];
                    let id = |i: usize| {
                        spans[i].map_or(ABSENT, |_| {
                            u32::try_from(i).expect("projection exceeds u32")
                        })
                    };
                    let pair = cl_ffi::cl_selection_range(id(0), id(1), id(2), id(3)).unwrap();
                    let range = (
                        spans[(pair >> 32) as usize].unwrap(),
                        spans[usize::try_from(pair & u64::from(u32::MAX)).unwrap()].unwrap(),
                    );
                    inputs.push((input.name, range, compile(self, &input.condition)?));
                }
                _ => unreachable!(),
            }
        }
        Ok(Selection {
            key: p.key,
            candidates: p.choice.candidates,
            winner: winner.unwrap(),
            guards,
            inputs,
        })
    }
}
