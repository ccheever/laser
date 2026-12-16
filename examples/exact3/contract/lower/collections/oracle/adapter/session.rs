fn word(n: usize) -> u32 {
    u32::try_from(n).expect("projection exceeds u32")
}

fn visit_order(attrs: &[Attr], inline: usize, scope: u32) -> Vec<u32> {
    let mut text = String::new();
    let ends: Vec<_> = attrs
        .iter()
        .map(|a| {
            text.push_str(&a.name);
            word(text.len())
        })
        .collect();
    let mut order = vec![0; attrs.len()];
    let n = k::cl_col_visits(text.as_bytes(), &ends, word(inline), scope, &mut order).unwrap();
    assert_ne!(n, u32::MAX);
    order.truncate(n as usize);
    order
}

impl Lowerer<'_> {
    fn collection_tables(&self) -> Vec<theme::Table> {
        let mut pool = Vec::new();
        let mut tuples = Vec::new();
        let mut meta = Vec::new();
        for entry in &self.theme {
            let name = word(pool.len());
            pool.push(entry.name.as_str());
            let role = entry
                .role
                .as_deref()
                .map(|s| {
                    pool.push(s);
                    word(pool.len() - 1)
                })
                .unwrap_or(u32::MAX);
            let default = word(pool.len());
            pool.push(entry.value.as_str());
            for s in &entry.slices {
                tuples.push(word(pool.len()));
                pool.push(s.as_str());
            }
            meta.extend([
                name,
                role,
                default,
                entry.kind as u32,
                u32::from(entry.inherited),
                word(tuples.len()),
            ]);
        }
        // Intern every name, role and tuple in one shared K namespace.
        let handles = super::origin::symbols(pool.iter().copied().map(Some));
        for row in meta.chunks_exact_mut(6) {
            for id in &mut row[..3] {
                if *id != u32::MAX {
                    *id = handles[*id as usize];
                }
            }
        }
        for id in &mut tuples {
            *id = handles[*id as usize];
        }
        let mut texts = vec![""; pool.len()];
        for (id, text) in handles.into_iter().zip(pool) {
            texts[id as usize] = text;
        }
        let count = k::cl_col_modes(&meta, &tuples, &mut []).unwrap();
        assert!(count != 0 && count != u32::MAX);
        let width = 2 * self.theme.len();
        let mut cells = vec![0; width * count as usize];
        assert_eq!(k::cl_col_modes(&meta, &tuples, &mut cells).unwrap(), count);
        (0..count as usize)
            .map(|mode| {
                theme::kinded(self.theme.iter().enumerate().filter_map(|(i, e)| {
                    let kind = super::theme::kernel_kind(e.kind)?;
                    let p = mode * width + 2 * i;
                    Some((
                        e.name.as_str(),
                        texts[cells[p] as usize],
                        false,
                        kind,
                        cells[p + 1] != 0,
                    ))
                }))
            })
            .collect()
    }

    fn collection_function(&self, name: &str) -> Option<(&contract_syntax::FnDecl, &Expr)> {
        let mut text = String::new();
        let ends: Vec<_> = self
            .collection_file
            .fns
            .iter()
            .map(|f| {
                text.push_str(&f.name);
                word(text.len())
            })
            .collect();
        text.push_str(name);
        let mut slots = vec![0; 4 * (ends.len() + 1).next_power_of_two()];
        let mut pair = [u32::MAX; 2];
        match k::cl_col_function(
            text.as_bytes(),
            &ends,
            word(self.collection_shared.len()),
            &mut slots,
            &mut pair,
        )
        .unwrap()
        {
            0 => None,
            1 => Some((
                collection_document::function(
                    self.collection_generation,
                    &self.collection_file.fns,
                    pair[0],
                ),
                &self.collection_shared[pair[1] as usize],
            )),
            _ => panic!("invalid function projection"),
        }
    }

    fn collection_class(&self, own: &[Attr], query: &str) -> Option<Vec<Attr>> {
        let mut text = String::new();
        let mut decls = vec![];
        let mut attrs = own.to_vec();
        let mut ids = Vec::new();
        for style in &self.collection_file.styles {
            text.push_str(&style.name);
            decls.push(word(text.len()));
            let (kept, omitted) = self.partition_inherited(&style.attrs, true);
            for plane in [&style.attrs, &kept, &omitted] {
                for a in plane {
                    ids.push(word(attrs.len()));
                    attrs.push(a.clone());
                }
                decls.push(word(ids.len()));
            }
            decls.push(u32::from(!style.params.is_empty()));
        }
        let mut arena = vec![0; text.len() + 4 * self.collection_file.styles.len()];
        let mut index = vec![0; 3 + 3 * self.collection_file.styles.len()];
        text.push_str(query);
        let names = super::origin::symbols(attrs.iter().map(|a| Some(a.name.as_str())));
        let mut output = vec![0; ids.len()];
        let n = k::cl_col_class(
            text.as_bytes(),
            &decls,
            &ids,
            &names,
            word(own.len()),
            &mut index,
            &mut arena,
            &mut output,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        if n == 0 {
            return None;
        }
        Some(
            output[..n as usize - 1]
                .iter()
                .map(|&i| attrs[i as usize].clone())
                .collect(),
        )
    }

    fn collection_classes(&self, attrs: &[Attr]) -> Option<Vec<Attr>> {
        let filtered = self.without_inherited(attrs);
        let attrs = filtered.as_deref().unwrap_or(attrs);
        match &literal(attrs, "class")?.value {
            Expr::Ident(name, _) => self.collection_class(attrs, name),
            Expr::Ternary(_, a, b, _) => {
                let (Expr::Ident(left, _), Expr::Ident(right, _)) = (&**a, &**b) else {
                    return None;
                };
                let x = self.collection_class(&[], left)?;
                let y = self.collection_class(&[], right)?;
                // Conditional shorthand pairing is owned by class.rs.
                super::class::rows(
                    attrs,
                    &|name| {
                        Some(if name == left {
                            x.as_slice()
                        } else {
                            y.as_slice()
                        })
                    },
                    &[],
                )
                .ok()
                .flatten()
                .map(|(_, rows)| rows)
            }
            _ => None,
        }
    }
}
