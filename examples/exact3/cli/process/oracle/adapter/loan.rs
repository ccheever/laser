// Native fields only. The K side supplies JSON keys, enum spellings,
// punctuation, argument quoting, rendering widths and record layout.
use exact_diag::{Action, Diagnostic, Range};
use exact_op::Envelope;
use serde_json::Value;
struct Loan(Vec<u8>);
impl Loan {
    fn word(&mut self, x: u32) {
        self.0.extend(x.to_le_bytes());
    }
    fn len(&mut self, n: usize) {
        self.word(n.try_into().unwrap())
    }
    fn wide(&mut self, x: u64) {
        self.0.extend(x.to_le_bytes());
    }
    fn string(&mut self, s: &str) {
        self.len(s.len());
        self.0.extend(s.as_bytes());
    }
    fn list<T>(&mut self, items: &[T], write: impl Fn(&mut Self, &T)) {
        self.len(items.len());
        for x in items {
            write(self, x);
        }
    }
    fn opt<T>(&mut self, item: &Option<T>, write: impl Fn(&mut Self, &T)) {
        self.word(item.is_some().into());
        if let Some(x) = item {
            write(self, x);
        }
    }
    fn argv(&mut self, argv: &[String]) {
        self.list(argv, |w, s| w.string(s));
    }
    fn range(&mut self, r: &Range) {
        self.string(&r.file);
        for n in [r.start, r.end, r.line, r.column] {
            self.wide(n as u64);
        }
    }
    fn diagnostic(&mut self, d: &Diagnostic) {
        self.string(&d.id);
        self.word(d.class as u32);
        self.word(d.severity as u32);
        self.string(&d.message);
        self.opt(&d.range, Self::range);
        for x in [&d.lost, &d.expected, &d.actual] {
            self.opt(x, |w, s| w.string(s));
        }
        self.list(&d.related, |w, r| {
            w.range(&r.range);
            w.string(&r.note);
        });
        self.opt(&d.host_fact, |w, h| {
            w.string(&h.host);
            w.string(&h.fact);
        });
        self.list(&d.fixes, |w, f| {
            w.string(&f.title);
            w.word(f.applicability as u32);
            match &f.action {
                Action::Edit { files } => {
                    w.word(0);
                    w.list(files, |w, e| {
                        w.string(&e.file);
                        w.string(&e.revision);
                        w.list(&e.replacements, |w, r| {
                            w.wide(r.start as u64);
                            w.wide(r.end as u64);
                            w.string(&r.text);
                        });
                    });
                }
                Action::Command { argv } => {
                    w.word(1);
                    w.argv(argv);
                }
            }
        });
        self.string(&d.doc);
        self.list(&d.consequences, Self::diagnostic);
    }
    fn value(&mut self, x: &Value) {
        match x {
            Value::Null => self.word(0),
            Value::Bool(b) => self.word(1 + u32::from(*b)),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    self.word(3);
                    self.wide(u);
                } else if let Some(i) = n.as_i64() {
                    self.word(4);
                    self.wide(i as u64);
                } else {
                    self.word(5);
                    self.wide(n.as_f64().unwrap().to_bits());
                }
            }
            Value::String(s) => {
                self.word(6);
                self.string(s);
            }
            Value::Array(a) => {
                self.word(7);
                self.list(a, Self::value);
            }
            Value::Object(o) => {
                self.word(8);
                self.len(o.len());
                for (k, v) in o {
                    self.string(k);
                    self.value(v);
                }
            }
        }
    }
    fn commands(&mut self, findings: &[Diagnostic], next: &[exact_op::Next]) {
        self.at(20);
        self.list(findings, Self::diagnostic);
        self.at(24);
        self.list(next, |w, n| {
            w.argv(&n.argv);
            w.string(&n.why);
            w.word(n.applicability as u32);
        });
    }
    fn envelope(e: &Envelope) -> Self {
        let mut w = Self(vec![0; 48]);
        w.0[0..4].copy_from_slice(&(e.verdict as u32).to_le_bytes());
        w.0[4..8].copy_from_slice(&e.exit_code.to_le_bytes());
        w.0[8..16].copy_from_slice(&e.receipt.elapsed_ms.to_le_bytes());
        w.at(16);
        w.string(&e.text);
        w.commands(&e.findings, &e.next);
        w.at(28);
        w.list(&e.artifacts, |w, a| {
            w.string(&a.path);
            w.wide(a.bytes);
            w.string(&a.revision);
        });
        w.at(32);
        w.string(&e.receipt.tool);
        w.at(36);
        w.string(&e.receipt.version);
        w.at(40);
        w.argv(&e.receipt.argv);
        w.at(44);
        w.value(&e.receipt.input);
        w
    }
    fn at(&mut self, i: usize) {
        let n = u32::try_from(self.0.len()).unwrap();
        self.0[i..i + 4].copy_from_slice(&n.to_le_bytes());
    }
}
