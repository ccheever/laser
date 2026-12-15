// Write a canonical typed transfer directly from the untouched Rust result.
use exact_cli::{
    parse::{parse, Grammar},
    spec::OpSpec,
};
use exact_diag::{Action, Applicability, Diagnostic, Fix};
use exact_op::{Arg, Request};
use std::path::Path;
use std::ptr;

pub struct Answer(pub Vec<u8>);
impl Answer {
    fn u(&mut self, v: usize) {
        self.0.extend(u32::try_from(v).unwrap().to_le_bytes())
    }
    fn text(&mut self, t: &str) {
        self.u(t.len());
        self.0.extend(t.as_bytes())
    }
    pub fn fix(&mut self, f: &Fix) {
        self.u(match f.applicability {
            Applicability::MachineApplicable => 0,
            Applicability::PossiblyWrong => 1,
            _ => panic!(),
        });
        self.text(&f.title);
        let Action::Command { argv } = &f.action else {
            panic!()
        };
        self.u(argv.len());
        for arg in argv {
            self.text(arg)
        }
    }
    pub fn diag(&mut self, d: &Diagnostic) {
        self.u(match d.id.as_str() {
            "cli.missing-verb" => 1,
            "cli.unknown-verb" => 2,
            "cli.host-unsupported" => 3,
            "cli.missing-argument" => 4,
            "cli.unexpected-argument" => 5,
            "cli.unknown-flag" => 6,
            "cli.argument-malformed" => 7,
            "explain.unknown-id" => 8,
            id => panic!("unexpected {id}"),
        });
        let r = d.range.as_ref().unwrap();
        self.text(&r.file);
        for n in [r.start, r.end, r.line, r.column] {
            self.u(n)
        }
        self.text(d.lost.as_deref().unwrap());
        self.text(&d.message);
        self.text(d.expected.as_deref().unwrap());
        self.text(d.actual.as_deref().unwrap());
        self.u(d.host_fact.is_some() as usize);
        if let Some(f) = &d.host_fact {
            self.text(&f.host);
            self.text(&f.fact)
        }
        self.u(d.fixes.len());
        for f in &d.fixes {
            self.fix(f)
        }
    }
    pub fn request(&mut self, g: &Grammar, op: &OpSpec, r: &Request) {
        self.u(0);
        self.u(g.ops.iter().position(|o| ptr::eq(o, op)).unwrap());
        self.u(r.host.map_or(0, |name| {
            1 + g.hosts.iter().position(|&h| name == h).unwrap()
        }));
        if let Some(t) = &r.target {
            self.text(t)
        } else {
            self.u(u32::MAX as usize)
        }
        for f in g.global_flags.iter().chain(op.flags) {
            self.u(r.flags[f.name] as usize)
        }
        let specs = if r.args.is_empty() { &[][..] } else { op.args };
        self.u(specs.len());
        for a in specs {
            match &r.args[a.name] {
                None => self.u(0),
                Some(Arg::String(t)) => {
                    self.u(1);
                    self.text(t)
                }
                Some(Arg::Path(t)) => {
                    self.u(2);
                    self.text(t.to_str().unwrap())
                }
                Some(Arg::Integer(v)) => {
                    self.u(3);
                    self.0.extend(v.to_le_bytes())
                }
            }
        }
    }
}
pub fn oracle(g: &Grammar, argv: &[String], cwd: &Path) -> Vec<u8> {
    let mut a = Answer(Vec::new());
    match parse(g, argv, cwd) {
        Ok((op, r)) => {
            assert_eq!(r.verb, op.verb);
            assert_eq!(r.cwd, cwd);
            assert_eq!(&r.argv[1..], argv);
            a.request(g, op, &r)
        }
        Err(ds) => {
            a.u(1);
            a.u(ds.len());
            for d in ds {
                a.diag(&d)
            }
        }
    }
    a.0
}
pub fn loan(args: &[String]) -> Vec<u8> {
    let mut result = Answer(Vec::with_capacity(4 + 8 * args.len()));
    result.u(args.len());
    let mut at = 4 + 4 * args.len();
    for s in args {
        result.u(at);
        at += 4 + s.len()
    }
    for s in args {
        result.text(s)
    }
    result.0
}
