        use crate::preflight::transport::Wire;
        let mut buffer = Wire(Vec::new());
        let mut strings: Vec<&str> = Vec::new();
        buffer.frame(8, |w| {
            w.frame(6, |w| for call in calls { w.string(call); });
            w.frame(6, |w| for &index in self.package_metadata.keys() {
                w.frame(8, |w| {
                    w.frame(2, |w| w.0.extend((index as u64).to_le_bytes()));
                    let origin = match &self.sources.origins[index] {
                        Origin::Pinned(name) | Origin::Package { name, .. } => Some(name.as_str()),
                        _ => None,
                    };
                    if let Some(name) = origin { strings.push(name); }
                    w.option(origin);
                    w.frame(6, |w| for m in &self.units[index].file.modules {
                        w.frame(8, |w| {
                            w.string(&m.name);
                            w.string(&m.declared);
                            strings.push(&m.declared);
                            w.flag(m.imported);
                        });
                    });
                    for kind in [super::Kind::Call,super::Kind::Component] {
                        w.frame(7, |w| {
                            if let Some((unique,_)) = &self.imports {
                                let entries = unique[index].iter().filter(|((k,_),_)| *k==kind);
                                for ((_,name),tag) in entries {
                                    strings.push(name);
                                    w.frame(8, |w| {
                                        w.string(name);
                                        w.string(tag);
                                    });
                                }
                            }
                        });
                    }
                });
            });
            w.frame(6, |w| for value in &strings { w.string(value); });
        });
