    use crate::preflight::transport::Wire;
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.flag(primary);
        w.frame(6, |w| names.iter().for_each(|name| w.string(name)));
        w.frame(6, |w| {
            for (unit, file) in self.units.iter().enumerate() {
                w.frame(8, |w| {
                    w.frame(6, |w| {
                        for c in &file.file.components {
                            w.frame(8, |w| {
                                w.string(&c.name);
                                w.frame(6, |w| {
                                    for node in Node::walk(&c.view) {
                                        if let Node::Use { name, .. } = node {
                                            w.string(name);
                                        }
                                    }
                                });
                            });
                        }
                    });
                    for table in [imports.map(|(u,_)| &u[unit]), imports.map(|(_,s)| &s[unit].names)] {
                        w.frame(7, |w| {
                            if let Some(table) = table {
                                // Canonicalize the unordered transport for reproducible probes.
                                let mut entries: Vec<_> = table.iter().filter(|((k,_),_)| *k == super::Kind::Component).collect();
                                entries.sort_by_key(|((_,name),_)| name);
                                for ((_,name),value) in entries {
                                    w.frame(8, |w| {
                                        w.string(name);
                                        w.string(value);
                                    });
                                }
                            }
                        });
                    }
                });
            }
        });
    });
