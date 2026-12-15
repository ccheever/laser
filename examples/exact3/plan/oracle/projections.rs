    // Keep typed observations separate from the original wire and diagnostic records.
    thread_local! {
        static ROWS: RefCell<Option<File>> = const { RefCell::new(None) };
    }
    fn begin_rows(name: &str) {
        ROWS.with(|f| f.replace(Some(File::create(format!("{name}.rows")).unwrap())));
    }
    #[derive(Default)]
    struct Fields(Vec<u8>);
    impl Fields {
        fn flush(self, mode: u8) {
            ROWS.with(|slot| {
                let mut slot = slot.borrow_mut();
                let file = slot.as_mut().unwrap();
                file.write_all(&[mode]).unwrap();
                file.write_all(&u32::try_from(self.0.len()).unwrap().to_le_bytes()).unwrap();
                file.write_all(&self.0).unwrap();
            });
        }
        fn word(&mut self, n: u32) { self.0.extend(n.to_le_bytes()); }
        fn count(&mut self, n: usize) { self.word(u32::try_from(n).unwrap()); }
        fn blob(&mut self, bytes: &[u8]) { self.count(bytes.len()); self.0.extend(bytes); }
        fn text(&mut self, s: &str) { self.blob(s.as_bytes()); }
        fn optional(&mut self, n: Option<u32>) {
            self.0.push(n.is_some().into());
            if let Some(value) = n { self.word(value); }
        }
        fn terms(&mut self, terms: &[(String, exact_plan::launch_set::Launch)]) {
            self.count(terms.len());
            for (key, term) in terms { self.text(key); self.term(term); }
        }
        fn term(&mut self, term: &exact_plan::launch_set::Launch) {
            use exact_plan::launch_set::Launch::*;
            match term {
                Literal(v) => { self.0.push(0); self.blob(&v.to_bytes()); }
                RouteName => self.0.push(1),
                Param(i) => { self.0.push(2); self.word((*i).into()); }
                Query(s) => { self.0.push(3); self.text(s); }
                Eq(a,b) => { self.0.push(4); self.term(a); self.term(b); }
                Not(a) => { self.0.push(5); self.term(a); }
                If(a,b,c) => { self.0.push(6); self.term(a); self.term(b); self.term(c); }
                Record(fields) => { self.0.push(7); self.terms(fields); }
                OptSome(a) => { self.0.push(8); self.term(a); }
            }
        }
        fn launches(mut self, set: &exact_plan::launch_set::LaunchSet) {
            use exact_plan::launch_set::LaunchBody::*;
            for visit in set.visits { self.word(visit); }
            self.count(set.rows.len());
            for row in &set.rows {
                for s in [&row.resource, &row.source, &row.method, &row.url, &row.origin] {
                    self.text(s);
                }
                self.count(row.headers.len());
                for (key, value) in &row.headers { self.text(key); self.text(value); }
                match &row.body {
                    Empty => self.0.push(0),
                    Json => self.0.push(1),
                    Graphql(s) => { self.0.push(2); self.text(s); }
                }
                self.term(&row.gate);
                self.terms(&row.args);
            }
            self.count(set.refused.len());
            for (name, reason, gate) in &set.refused {
                self.text(name);
                self.text(reason);
                self.0.push(gate.is_some().into());
                if let Some(gate) = gate { self.term(gate); }
            }
            self.flush(5);
        }
        fn declaration(&mut self, d: &Declaration) {
            self.text(&d.name);
            self.word(d.shape.0);
            self.word(d.key.0);
            self.0.push(d.authority);
            self.blob(&d.order);
            self.word(d.region.0);
            self.0.extend(d.pitch.to_bits().to_le_bytes());
            for id in [d.pending, d.current, d.failure] { self.word(id.0); }
            self.count(d.sites.len());
            for site in d.sites.iter() {
                self.word(site.action.0);
                self.word(site.statement_offset);
                self.0.push(site.operation as u8);
                self.word(site.argument.offset);
                self.word(site.argument.len);
                self.optional(site.result.map(|id| id.0));
                self.optional(site.pending.map(|id| id.0));
            }
            self.count(d.entities.len());
            for entity in &d.entities { self.text(entity); }
            self.0.push(d.served.is_some().into());
            if let Some(served) = &d.served {
                self.word(served.source.0);
                self.optional(served.second_key.map(|id| id.0));
                self.count(served.field_pointers.len());
                for pointer in &served.field_pointers { self.text(pointer); }
            }
        }
        fn encode(mut self, decls: &[Declaration]) {
            self.count(decls.len());
            for d in decls { self.declaration(d); }
            self.flush(10);
        }
        fn decoded(mut self, mode: u8, result: &Result<CollectionPlan, Error>) {
            if let Ok(p) = result {
                self.declaration(p.declaration());
                self.0.push(p.projected_order().is_some().into());
                if let Some((id, descending)) = p.projected_order() {
                    self.word(id.0);
                    self.0.push(descending.into());
                }
                self.0.push(p.account_partition().is_some().into());
                if let Some(policy) = p.account_partition() {
                    assert_eq!(policy, exact_plan::collection::AccountPartition::keep_sealed());
                }
                self.0.push(p.paging().is_some().into());
                if let Some(page) = p.paging() {
                    self.word(page.max_pages.into());
                    self.0.push(page.body_cursor().is_some().into());
                    if let Some((pointer, query)) = page.body_cursor() {
                        self.text(pointer);
                        self.text(query);
                    }
                }
            }
            self.flush(mode);
        }
    }
