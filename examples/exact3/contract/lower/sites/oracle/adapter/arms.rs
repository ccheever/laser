use projection::{coords, Shape, ABSENT};
struct Index<'a> {
    sites: Vec<AuthoredAttribute<'a>>,
    keys: Vec<u32>,
    slots: Vec<u32>,
    #[cfg(test)]
    count: usize,
}
pub(crate) struct Authored<'a> {
    file: &'a File,
    attrs: OnceCell<Index<'a>>,
}
impl<'a> Authored<'a> {
    pub fn new(file: &'a File) -> Self {
        Self {
            file,
            attrs: OnceCell::new(),
        }
    }
    fn get(&self, span: Span) -> Option<&AuthoredAttribute<'a>> {
        let index = self.attrs.get_or_init(|| {
            let sites: Vec<_> = self.file.authored_attributes().collect();
            let keys: Vec<_> = sites
                .iter()
                .flat_map(|v| coords(v.attribute().span))
                .collect();
            let mut slots = vec![0; 2 * sites.len() + 1];
            let n = cl_ffi::cl_selection_index(&keys, &mut slots).unwrap();
            assert_ne!(n, ABSENT);
            Index {
                sites,
                keys,
                slots,
                #[cfg(test)]
                count: n as usize,
            }
        });
        let i = cl_ffi::cl_selection_lookup(&index.keys, &index.slots, &coords(span)).unwrap();
        index.sites.get(i as usize)
    }
    #[cfg(test)]
    fn indexed_count(&self) -> usize {
        self.attrs.get().map_or(0, |i| i.count)
    }

    pub fn record(
        &self,
        sites: &mut crate::Sites,
        node: exact_plan::NodesId,
        plan: &Plan,
        bindings: &[BindingsRow],
        origins: &[Origin],
        competing: &BTreeSet<u16>,
        looks: &[(u8, Vec<BindingsRow>)],
        class: Option<&Attr>,
        styles: &BTreeMap<String, Vec<Attr>>,
    ) {
        let rows = projection::bindings(bindings, origins);
        let conflicts = projection::conflicts(competing, looks);
        let mut class_ids = [ABSENT; 2];
        let mut classes = vec![];
        if let Some(attr) = class {
            let ids = |v: &Expr| {
                if let Expr::Ident(name, _) = v {
                    styles.keys().position(|k| k == name).map_or(ABSENT, |i| {
                        u32::try_from(i).expect("projection exceeds u32")
                    })
                } else {
                    ABSENT
                }
            };
            class_ids = match &attr.value {
                Expr::Ternary(_, a, b, _) => [ids(a), ids(b)],
                other => [ids(other), ABSENT],
            };
            for (i, attrs) in styles.values().enumerate() {
                for a in attrs {
                    for row in crate::anatomy::rows_of(a) {
                        classes.extend([
                            u32::try_from(i).expect("projection exceeds u32"),
                            row as u32,
                        ]);
                    }
                }
            }
        }
        for (i, b) in rows.chunks_exact(6).enumerate() {
            if !cl_ffi::cl_selection_needs_index(b[0], b[4], b[5]).unwrap() {
                continue;
            }
            let written = origins[i].written().unwrap();
            let Some(site) = self.get(written.span) else {
                continue;
            };
            let shape = Shape::from(site);
            let name = &site.attribute().name;
            let mut info = [0; 10];
            let mut code = [0; 34];
            let n = cl_ffi::cl_selection_record(
                node.0,
                u32::try_from(i).expect("projection exceeds u32"),
                u32::try_from(sites.arm_program.len()).expect("projection exceeds u32"),
                &rows,
                &shape.words,
                &shape.rows,
                &conflicts,
                &classes,
                class_ids[0],
                class_ids[1],
                name.as_bytes(),
                written.name.as_bytes(),
                shape.canonical.as_bytes(),
                &plan.code,
                shape.bits[0],
                shape.bits[1],
                &mut info,
                &mut code,
            )
            .unwrap();
            if n == ABSENT {
                // Use the Plan accessor to reproduce its range panic.
                let _ = plan.code(bindings[i].expr);
                panic!("selection projection refused");
            }
            if n == 0 {
                continue;
            }
            let span = |i: usize| shape.spans[info[i] as usize];
            sites.arm_program.extend_from_slice(&code[..n as usize]);
            sites.attribute_arms.push(AttributeArms {
                key: ((info[0] as u64) << 32) | info[1] as u64,
                attribute: name.clone(),
                winner: Code {
                    offset: info[2],
                    len: info[3],
                },
                leaves: [[span(4), span(5)], [span(6), span(7)]],
                condition: [span(8), span(9)],
            });
        }
    }
}
