        use crate::preflight::transport::Wire;
        let views = |w: &mut Wire| {
            w.frame(7, |w| for (name,view) in &self.sources.views {
                w.frame(8, |w| { w.string(name); w.string(&view.package); });
            });
        };
        let mut initial = Wire(Vec::new());
        initial.frame(8, |w| {
            if self.imports.is_some() { views(w); } else { w.option(None); }
        });
        if !cli_k::cli_targets_needs_tags(&initial.0).unwrap() { return; }
        let scopes = &self.imports.as_ref().unwrap().1;
        let legacy = crate::native::roster(manifest).unwrap_or_default();
        let mut packet = Wire(Vec::new());
        let mut spans = Vec::new();
        packet.frame(8, |w| {
            views(w);
            w.frame(6, |w| for tag in &legacy { w.string(tag); });
            w.frame(6, |w| for (unit,scope) in self.units.iter().zip(scopes) {
                w.frame(8, |w| {
                    w.frame(7, |w| for ((kind,name),bound) in &scope.names {
                        if *kind==super::Kind::Component {
                            w.frame(8, |w| { w.string(name); w.string(bound); });
                        }
                    });
                    w.frame(6, |w| for (tag,span) in contract_lower::module_tags(&unit.file) {
                        w.string(&tag);
                        spans.push(span);
                    });
                });
            });
        });
        let result=crate::targets_binding::write(&packet.0,cli_k::cli_targets_tags);
        let mut fields=crate::targets_binding::Fields(&result);
        while !fields.0.is_empty() {
            let span=spans[fields.word()];
            let code=fields.read();
            let why=fields.read();
            self.edge_errors.push(self.sources.resolve(super::name_error(&code,why,span)));
        }
