// The bridge preserves field order, duplicate uses, map order and Value tags.
// K reads a private loan using module-schema's length-prefixed row protocol.
use super::*;

pub(crate) struct Wire(pub Vec<u8>);

impl Wire {
    pub fn frame(&mut self, tag: u8, add: impl FnOnce(&mut Self)) {
        let start = self.0.len();
        self.0.extend_from_slice(&[0, 0, 0, 0, tag]);
        add(self);
        let len = u32::try_from(self.0.len() - start - 4).unwrap();
        self.0[start..start + 4].copy_from_slice(&len.to_le_bytes());
    }

    pub fn string(&mut self, s: &str) {
        self.frame(1, |w| w.0.extend_from_slice(s.as_bytes()));
    }

    pub fn flag(&mut self, b: bool) {
        self.frame(3, |w| w.0.push(b.into()));
    }

    pub fn option(&mut self, s: Option<&str>) {
        match s {
            None => self.frame(0, |_| {}),
            Some(s) => self.string(s),
        }
    }

    pub fn value(&mut self, v: &Value) {
        match v {
            Value::Null => self.option(None),
            Value::Bool(b) => self.flag(*b),
            Value::Number(x) => {
                if let Some(n) = x.as_u64() {
                    self.frame(2, |w| w.0.extend(n.to_le_bytes()))
                } else if let Some(n) = x.as_i64() {
                    self.frame(4, |w| w.0.extend(n.to_le_bytes()))
                } else {
                    self.frame(5, |w| w.0.extend(x.as_f64().unwrap().to_le_bytes()))
                }
            }
            Value::String(s) => self.string(s),
            Value::Array(a) => self.frame(6, |w| a.iter().for_each(|v| w.value(v))),
            Value::Object(m) => self.map(m, Wire::value),
        }
    }

    fn map<'a, T: 'a>(&mut self, map: impl IntoIterator<Item = (&'a String, &'a T)>, add: fn(&mut Self, &T)) {
        self.frame(7, |w| {
            for (key, val) in map {
                w.frame(8, |w| {
                    w.string(key);
                    add(w, val);
                });
            }
        });
    }

    fn strings<'a>(&mut self, values: impl IntoIterator<Item = &'a str>) {
        self.frame(6, |w| values.into_iter().for_each(|s| w.string(s)));
    }

    fn grants(&mut self, values: &[GrantSpec]) {
        self.frame(6, |w| {
            for g in values {
                match g {
                    GrantSpec::Capability { name } => w.frame(9, |w| w.string(name)),
                    GrantSpec::UrlOrigin { capability, arg } => w.frame(10, |w| {
                        w.string(capability);
                        w.string(arg);
                    }),
                    GrantSpec::PathPrefix { capability, arg } => w.frame(11, |w| {
                        w.string(capability);
                        w.string(arg);
                    }),
                }
            }
        });
    }

    fn row(&mut self, r: &Requirements) {
        self.frame(8, |w| {
            w.grants(&r.grants);
            w.strings(r.required_config_keys.iter().map(String::as_str));
            w.strings(r.usage_descriptions.iter().map(String::as_str));
            w.strings(r.android_permissions.iter().map(String::as_str));
            w.map(&r.target_refusals, |w, v| w.string(v));
        });
    }

    fn config(&mut self, config: &LegacyConfig) {
        self.map(config, |w, fields| w.map(fields, |w, f| {
            w.frame(8, |w| {
                w.value(&f.required);
                w.option(f.missing.as_deref());
                w.string(&f.kind);
            })
        }));
    }

    fn operation(&mut self, op: &Operation, slice: Option<&str>) {
        self.frame(8, |w| {
            w.string(&op.name);
            w.grants(&op.grants);
            w.strings(op.alternatives.iter().map(String::as_str));
            w.option(slice);
        });
    }

    fn package(&mut self, p: &PackageUse<'_>) {
        self.frame(8, |w| {
            w.string(p.name);
            match p.metadata {
                None => w.option(None),
                Some(PackageRequirements::Module(m)) => w.frame(12, |w| {
                    w.frame(6, |w| {
                        for op in &m.operations {
                            w.operation(&op.operation, Some(&op.slice));
                        }
                    });
                    w.config(&m.config);
                    w.map(&m.slices, Wire::row);
                    w.map(&m.target_refusals, |w, v| w.string(v));
                    w.map(&m.target_requirements, Wire::row);
                }),
                Some(PackageRequirements::Interface(i)) => w.frame(13, |w| {
                    w.frame(6, |w| {
                        for op in &i.operations {
                            w.operation(op, None);
                        }
                    });
                    w.config(&i.config);
                }),
            }
            w.strings(p.operations.iter().copied());
        });
    }
}

pub(super) fn packages(manifest: &Manifest, target: Option<&str>, used: &[PackageUse<'_>], saved: &[PackageUse<'_>], complete: bool) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.value(&manifest.json);
        w.option(target);
        w.frame(6, |w| used.iter().chain(saved).for_each(|p| w.package(p)));
        w.flag(complete);
    });
    buffer.0
}

pub(crate) fn findings(diagnostics: &[PreflightDiagnostic]) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        for d in diagnostics {
            w.frame(8, |w| {
                w.string(&d.code);
                w.string(&d.pointer);
            })
        }
    });
    buffer.0
}

pub(crate) fn slices(plan: &exact_plan::Plan) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.frame(6, |w| {
            for m in &plan.modules {
                w.frame(8, |w| {
                    w.string(plan.str(m.package));
                    w.string(plan.str(m.request));
                });
            }
        });
        w.strings(plan.views.iter().map(|view| plan.str(view.package)));
    });
    buffer.0
}

pub(crate) fn target_packet(plan: &exact_plan::Plan, target: &str, replies: Option<&[Value]>) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.string(target);
        w.frame(6, |w| {
            for m in &plan.modules {
                w.frame(8, |w| {
                    w.string(plan.str(m.package));
                    w.string(plan.str(m.request));
                });
            }
        });
        if let Some(replies) = replies {
            w.frame(6, |w| {
                for reply in replies {
                    w.value(reply);
                }
            });
        }
    });
    buffer.0
}

pub(crate) fn interface(declaration: &Value) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| w.value(declaration));
    buffer.0
}

pub(crate) fn diagnostic(d: &PreflightDiagnostic) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.string(&d.code);
        w.string(d.file.to_str().unwrap_or_default());
        w.string(&d.pointer);
        w.string(&d.remedy);
        w.option(d.name.as_deref());
    });
    buffer.0
}

pub(crate) fn entry(snapshot: bool, kind: Option<&str>, watch: Option<&str>, diagnostics: Option<&[PreflightDiagnostic]>) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.flag(snapshot);
        w.option(kind);
        w.option(watch);
        if let Some(rows) = diagnostics {
            w.0.extend(findings(rows));
        }
    });
    buffer.0
}

pub(crate) fn query(value: &Value, name: Option<&str>) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| {
        w.value(value);
        w.option(name);
    });
    buffer.0
}

pub(crate) fn ordered(rows: &[PreflightDiagnostic], encode: fn(&[u8],&mut [u8])->Result<i64,cli_k::ffi::LaserError>) -> Vec<u8> {
    let mut buffer = Wire(Vec::new());
    buffer.frame(8, |w| for d in rows {
        w.frame(8, |w| {
            w.string(&d.code);
            w.frame(6, |w| for part in d.file.components() {
                use std::path::Component::*;
                let tag=match part {
                    Prefix(_)=>"0", RootDir=>"1", CurDir=>"2", ParentDir=>"3", Normal(_)=>"4"
                };
                let bytes=part.as_os_str().as_encoded_bytes();
                let data=crate::targets_binding::write(bytes,encode);
                w.frame(1, |w| { w.0.extend(tag.as_bytes()); w.0.extend(data); });
            });
            w.string(&d.pointer);
            w.string(&d.remedy);
            w.option(d.name.as_deref());
        });
    });
    buffer.0
}
