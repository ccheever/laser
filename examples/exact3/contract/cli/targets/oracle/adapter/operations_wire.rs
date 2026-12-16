        use crate::preflight::transport::Wire;
        let mut buffer = Wire(Vec::new());
        let mut strings = std::collections::BTreeMap::new();
        buffer.frame(8, |w| {
            w.frame(6, |w| for call in calls { w.string(call); });
            w.frame(6, |w| for &index in self.package_metadata.keys() {
                w.frame(8, |w| {
                    w.frame(2, |w| w.0.extend((index as u64).to_le_bytes()));
                    let origin = match &self.sources.origins[index] {
                        Origin::Pinned(name) | Origin::Package { name, .. } => Some(name.as_str()),
                        _ => None,
                    };
                    if let Some(name) = origin { strings.insert(name,name); }
                    w.option(origin);
                    w.frame(6, |w| for m in &self.units[index].file.modules {
                        w.frame(8, |w| {
                            w.string(&m.name);
                            w.string(&m.declared);
                            strings.insert(&m.declared,&m.declared);
                            w.flag(m.imported);
                        });
                    });
                    for kind in [super::Kind::Call,super::Kind::Component] {
                        w.frame(7, |w| {
                            if let Some((unique,_)) = &self.imports {
                                let mut entries: Vec<_> = unique[index].iter().filter(|((k,_),_)| *k==kind).collect();
                                entries.sort_by_key(|((_,name),_)| name);
                                for ((_,name),tag) in entries {
                                    strings.insert(name,name);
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
        });
