//! Benchmark control only. Give Rust the same two passes and exact
//! output loan as K, starting from its native validated operation.
use exact_cli::{
    spec::{ArgSpec, OpSpec},
    table::GLOBAL_FLAGS,
};

struct Writer<'a> {
    dst: &'a mut [u8],
    count: usize,
}

impl Writer<'_> {
    fn add(&mut self, s: &str) {
        let end = self.count + s.len();
        if let Some(dst) = self.dst.get_mut(self.count..end) {
            dst.copy_from_slice(s.as_bytes());
        }
        self.count = end;
    }

    fn list<'a>(&mut self, words: impl Iterator<Item = &'a str>) {
        for (i, word) in words.enumerate() {
            if i > 0 {
                self.add(", ");
            }
            self.add(word);
        }
    }

    fn arg(&mut self, a: &ArgSpec) {
        if a.positional {
            self.add("<");
            self.add(a.name);
        } else {
            self.add("--");
            self.add(a.name);
            self.add(" <");
            self.add(a.kind.word());
        }
        self.add(">");
    }

    fn need(&mut self, required: bool, help: &str) {
        self.add(if required { "required. " } else { "optional. " });
        self.add(help);
        self.add("\n");
    }

    fn usage(&mut self, op: &OpSpec) {
        self.add("exact ");
        self.add(op.verb);
        if !op.hosts.is_empty() {
            self.add(if op.engine || op.host_optional {
                " [host]"
            } else {
                " <host>"
            });
        }
        if let Some(t) = &op.target {
            self.add(if t.required { " <" } else { " [" });
            self.add(t.name);
            self.add(if t.required { ">" } else { "]" });
        }
        for a in op.args {
            self.add(if a.required { " " } else { " [" });
            self.arg(a);
            if !a.required {
                self.add("]");
            }
        }
        for f in op.flags {
            self.add(" [--");
            self.add(f.name);
            self.add("]");
        }
    }

    fn write(&mut self, op: &OpSpec) -> usize {
        self.add("exact ");
        self.add(op.verb);
        self.add(": ");
        self.add(op.summary);
        self.add("\n\nUsage: ");
        self.usage(op);
        self.add("\n\n");
        self.add(op.description);
        self.add("\n\nHosts: ");
        self.list(op.hosts.iter().copied());
        self.add(match (op.hosts.is_empty(), op.engine, op.host_optional) {
            (true, true, _) => "the session's engine.\n",
            (true, false, _) => "none; it takes no host.\n",
            (false, true, _) => "; or none, for the session's engine.\n",
            (false, false, true) => "; optional (with none, serves the app interactively).\n",
            _ => "; it needs one.\n",
        });
        if let Some(t) = &op.target {
            self.add("Target: <");
            self.add(t.name);
            self.add(">, ");
            self.need(t.required, t.help);
        } else {
            self.add("Target: none.\n");
        }
        if !op.args.is_empty() {
            self.add("Arguments:\n");
        }
        for a in op.args {
            self.add("  ");
            self.arg(a);
            self.add("  ");
            self.need(a.required, a.help);
        }
        if let Some(width) = op.flags.iter().map(|f| f.name.len()).max() {
            self.add("Flags:\n");
            for f in op.flags {
                self.add("  --");
                self.add(f.name);
                for _ in f.name.chars().count()..width {
                    self.add(" ");
                }
                self.add("  ");
                self.add(f.help);
                self.add("\n");
            }
        }
        self.add("Global flags: ");
        for (i, f) in GLOBAL_FLAGS.iter().enumerate() {
            if i > 0 {
                self.add(", ");
            }
            self.add("--");
            self.add(f.name);
        }
        self.add(".\nSide effects: ");
        if op.side_effects.is_empty() {
            self.add("none");
        }
        self.list(op.side_effects.iter().map(|s| s.word()));
        self.add(".\nProgress: ");
        self.add(op.progress.word());
        self.add(". Cancellation: ");
        self.add(op.cancellation.word());
        self.add(".\nRefusals: ");
        if !op.refusals.is_empty() {
            self.list(op.refusals.iter().map(|id| id.name));
            self.add(", and ");
        }
        self.add("the parser's.\n`exact explain <id>` explains a refusal.\n");
        self.count
    }
}

pub fn verb(op: &OpSpec) -> String {
    let len = Writer {
        dst: &mut [],
        count: 0,
    }
    .write(op);
    let mut text = vec![0; len];
    assert_eq!(
        Writer {
            dst: &mut text,
            count: 0
        }
        .write(op),
        len
    );
    String::from_utf8(text).unwrap()
}
