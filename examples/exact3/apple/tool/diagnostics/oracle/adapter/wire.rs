// Only storage projections cross this interface. K owns record names,
// JSON syntax, escaping, number rendering and parsing.
use exact_diag::{
    Action, Applicability, Class, Diagnostic, FileEdit, Fix, HostFact, Range, Related, Replacement,
    Severity,
};
use exact_op::Next;
use serde_json::Value;

#[derive(Default)]
struct Loan {
    text: Vec<u8>,
    rows: Vec<u64>,
}

impl Loan {
    fn row(&mut self, tag: u64, val: u64) {
        self.rows.extend([tag, val]);
    }
    fn string(&mut self, s: &str) {
        self.text.extend(s.as_bytes());
        self.row(5, self.text.len() as u64);
    }
    fn option<T>(&mut self, v: Option<&T>, f: impl FnOnce(&mut Self, &T)) {
        match v {
            None => self.row(0, 0),
            Some(v) => f(self, v),
        }
    }
    fn array<T>(&mut self, v: &[T], f: impl Fn(&mut Self, &T)) {
        self.row(6, v.len() as u64);
        for item in v {
            f(self, item);
        }
    }
    fn strings(&mut self, v: &[String]) {
        self.array(v, |w, s| w.string(s));
    }
    fn value(&mut self, v: &Value) {
        match v {
            Value::Null => self.row(0, 0),
            Value::Bool(x) => self.row(1, *x as u64),
            Value::Number(x) if x.is_u64() => self.row(2, x.as_u64().unwrap()),
            Value::Number(x) if x.is_i64() => self.row(3, x.as_i64().unwrap() as u64),
            Value::Number(x) => self.row(4, x.as_f64().unwrap().to_bits()),
            Value::String(x) => self.string(x),
            Value::Array(xs) => self.array(xs, Self::value),
            Value::Object(xs) => {
                self.row(7, 2 * xs.len() as u64);
                for (key, val) in xs {
                    self.string(key);
                    self.value(val);
                }
            }
        }
    }
    fn location(&mut self, r: &Range) {
        self.row(9, 5);
        self.string(&r.file);
        for n in [r.start, r.end, r.line, r.column] {
            self.row(2, n as u64);
        }
    }
    fn finding(&mut self, f: &Diagnostic) {
        self.row(8, 13);
        self.string(&f.id);
        self.row(19, f.class as u64);
        self.row(20, f.severity as u64);
        self.string(&f.message);
        self.option(f.range.as_ref(), Self::location);
        for word in [&f.lost, &f.expected, &f.actual] {
            self.option(word.as_ref(), |w, s| w.string(s));
        }
        self.array(&f.related, |w, r| {
            w.row(10, 2);
            w.location(&r.range);
            w.string(&r.note);
        });
        self.option(f.host_fact.as_ref(), |w, h| {
            w.row(11, 2);
            w.string(&h.host);
            w.string(&h.fact);
        });
        self.array(&f.fixes, |w, x| {
            w.row(12, 3);
            w.string(&x.title);
            w.row(21, x.applicability as u64);
            match &x.action {
                Action::Command { argv } => {
                    w.row(16, 2);
                    w.row(22, 1);
                    w.strings(argv);
                }
                Action::Edit { files } => {
                    w.row(15, 2);
                    w.row(22, 0);
                    w.array(files, |w, file| {
                        w.row(13, 3);
                        w.string(&file.file);
                        w.string(&file.revision);
                        w.array(&file.replacements, |w, r| {
                            w.row(14, 3);
                            w.row(2, r.start as u64);
                            w.row(2, r.end as u64);
                            w.string(&r.text);
                        });
                    });
                }
            }
        });
        self.string(&f.doc);
        self.array(&f.consequences, Self::finding);
    }
    fn artifact(&mut self, a: &Artifact) {
        self.row(17, 3);
        self.string(&a.path);
        self.string(&a.revision);
        self.row(2, a.bytes);
    }
    fn next(&mut self, n: &Next) {
        self.row(18, 3);
        self.strings(&n.argv);
        self.string(&n.why);
        self.row(21, n.applicability as u64);
    }
    fn encode(&self) -> Vec<u8> {
        let mut stack = vec![0; 3 * (self.rows.len() / 2)];
        let mut d = vec![0; self.text.len() + self.rows.len() * 16 + 64];
        loop {
            let n =
                diag_k::at_diagnostics_encode(&self.text, &self.rows, &mut stack, &mut d).unwrap();
            assert_ne!(n, 0);
            if n != u32::MAX {
                d.truncate(n as usize);
                return d;
            }
            d.resize(d.len().checked_mul(2).unwrap(), 0);
        }
    }
    fn call(&self, mode: u32) -> Value {
        project(&diag_bytes(mode, &self.encode()))
    }
    fn tuple(count: u64) -> Self {
        let mut loan = Self::default();
        loan.row(6, count);
        loan
    }
}

fn project(wire: &[u8]) -> Value {
    let mut bytes = vec![0; wire.len()];
    let mut rows = vec![0; 2 * wire.len()];
    let used = diag_k::at_diagnostics_unpack(
        wire,
        &mut vec![0; wire.len()],
        &mut vec![0; 4 * wire.len() + 4],
        &mut bytes,
        &mut rows,
    )
    .unwrap();
    assert!(used > 0);
    let mut fields = rows[..used as usize].chunks_exact(2);
    fn item<'a>(
        fields: &mut std::slice::ChunksExact<'_, u64>,
        text: &mut &'a [u8],
        offset: &mut usize,
    ) -> Value {
        let pair = fields.next().unwrap();
        let n = pair[1];
        match pair[0] {
            0 => Value::Null,
            1 => Value::Bool(n != 0),
            2 => Value::from(n),
            3 => Value::from(n as i64),
            4 => Value::from(f64::from_bits(n)),
            5 => {
                let (a, b) = text.split_at(n as usize - *offset);
                *text = b;
                *offset = n as usize;
                Value::String(String::from_utf8(a.to_vec()).unwrap())
            }
            6 => Value::Array((0..n).map(|_| item(fields, text, offset)).collect()),
            7 => Value::Object(
                (0..n / 2)
                    .map(|_| {
                        let key = item(fields, text, offset);
                        (word(&key), item(fields, text, offset))
                    })
                    .collect(),
            ),
            _ => unreachable!(),
        }
    }
    let result = item(&mut fields, &mut bytes.as_slice(), &mut 0);
    assert!(fields.next().is_none());
    result
}
fn word(v: &Value) -> String {
    v.as_str().unwrap().into()
}
fn list<T>(v: &Value, f: impl Fn(&Value) -> T) -> Vec<T> {
    v.as_array().unwrap().iter().map(f).collect()
}
fn optional<T>(v: &Value, f: impl Fn(&Value) -> T) -> Option<T> {
    (!v.is_null()).then(|| f(v))
}

// These are already validated records. The storage may be positional
// or named, and a unit variant may have its null payload spelled out.
fn column<'a>(v: &'a Value, index: usize, name: &str) -> &'a Value {
    if v.is_array() {
        &v[index]
    } else {
        &v[name]
    }
}
fn variant(v: &Value) -> &str {
    match v {
        Value::Object(o) => o.keys().next().unwrap(),
        _ => v.as_str().unwrap(),
    }
}
fn applicability(v: &Value) -> Applicability {
    match variant(v) {
        "none" => Applicability::None,
        "possibly-wrong" => Applicability::PossiblyWrong,
        "machine-applicable" => Applicability::MachineApplicable,
        _ => unreachable!(),
    }
}
fn location(v: &Value) -> Range {
    let number = |i, k| column(v, i, k).as_u64().unwrap() as usize;
    Range {
        file: word(column(v, 0, "file")),
        start: number(1, "start"),
        end: number(2, "end"),
        line: number(3, "line"),
        column: number(4, "column"),
    }
}
fn finding(v: &Value) -> Diagnostic {
    let col = |i, k| column(v, i, k);
    Diagnostic {
        id: word(col(0, "id")),
        class: match variant(col(1, "class")) {
            "finding" => Class::Finding,
            "usage" => Class::Usage,
            "environment" => Class::Environment,
            "internal" => Class::Internal,
            _ => unreachable!(),
        },
        severity: match variant(col(2, "severity")) {
            "error" => Severity::Error,
            "warning" => Severity::Warning,
            _ => unreachable!(),
        },
        message: word(col(3, "message")),
        range: optional(col(4, "range"), location),
        lost: optional(col(5, "lost"), word),
        expected: optional(col(6, "expected"), word),
        actual: optional(col(7, "actual"), word),
        related: list(col(8, "related"), |r| Related {
            range: location(column(r, 0, "range")),
            note: word(column(r, 1, "note")),
        }),
        host_fact: optional(col(9, "host_fact"), |h| HostFact {
            host: word(column(h, 0, "host")),
            fact: word(column(h, 1, "fact")),
        }),
        fixes: list(col(10, "fixes"), |x| {
            let a = column(x, 2, "action");
            Fix {
                title: word(column(x, 0, "title")),
                applicability: applicability(column(x, 1, "applicability")),
                action: match variant(column(a, 0, "kind")) {
                    "command" => Action::Command {
                        argv: list(column(a, 1, "argv"), word),
                    },
                    "edit" => Action::Edit {
                        files: list(column(a, 1, "files"), |f| FileEdit {
                            file: word(column(f, 0, "file")),
                            revision: word(column(f, 1, "revision")),
                            replacements: list(column(f, 2, "replacements"), |r| Replacement {
                                start: column(r, 0, "start").as_u64().unwrap() as usize,
                                end: column(r, 1, "end").as_u64().unwrap() as usize,
                                text: word(column(r, 2, "text")),
                            }),
                        }),
                    },
                    _ => unreachable!(),
                },
            }
        }),
        doc: word(col(11, "doc")),
        consequences: list(col(12, "consequences"), finding),
    }
}
