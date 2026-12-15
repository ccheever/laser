// Wire constructors for the diag schema. Only K walks the source map,
// supplies missing optionals and validates names, types and enum cases.
use super::{k, Action, Applicability, Diagnostic, Fix, Range, Reader};
use exact_diag::{Class, FileEdit, HostFact, Related, Replacement, Severity};

fn text(r: &mut Reader) -> String {
    assert_eq!(r.num(), 1);
    r.text()
}

fn number(r: &mut Reader) -> usize {
    assert_eq!(r.num(), 2);
    usize::try_from(u64::from_le_bytes(r.take(8).try_into().unwrap())).unwrap()
}

fn list<T>(r: &mut Reader, code: usize, f: fn(&mut Reader) -> T) -> Vec<T> {
    assert_eq!(r.num(), code);
    (0..r.num()).map(|_| f(r)).collect()
}

fn optional<T>(r: &mut Reader, f: fn(&mut Reader) -> T) -> Option<T> {
    if r.0.starts_with(&5u32.to_le_bytes()) {
        r.take(4);
        None
    } else {
        Some(f(r))
    }
}

fn range(r: &mut Reader) -> Range {
    assert_eq!(r.num(), 11);
    Range {
        file: text(r),
        start: number(r),
        end: number(r),
        line: number(r),
        column: number(r),
    }
}

fn fix(r: &mut Reader) -> Fix {
    assert_eq!(r.num(), 14);
    let title = text(r);
    assert_eq!(r.num(), 8);
    let applicability = match r.num() {
        1 => Applicability::MachineApplicable,
        2 => Applicability::PossiblyWrong,
        3 => Applicability::None,
        _ => unreachable!(),
    };
    assert_eq!(r.num(), 15);
    let action = match r.num() {
        0 => Action::Command {
            argv: list(r, 29, text),
        },
        1 => Action::Edit {
            files: list(r, 26, |r| {
                assert_eq!(r.num(), 16);
                FileEdit {
                    file: text(r),
                    revision: text(r),
                    replacements: list(r, 27, |r| {
                        assert_eq!(r.num(), 17);
                        Replacement {
                            start: number(r),
                            end: number(r),
                            text: text(r),
                        }
                    }),
                }
            }),
        },
        _ => unreachable!(),
    };
    Fix {
        title,
        applicability,
        action,
    }
}

fn diagnostic(r: &mut Reader) -> Diagnostic {
    assert_eq!(r.num(), 10);
    let id = text(r);
    assert_eq!(r.num(), 6);
    let class = match r.num() {
        1 => Class::Finding,
        2 => Class::Usage,
        3 => Class::Environment,
        4 => Class::Internal,
        _ => unreachable!(),
    };
    assert_eq!(r.num(), 7);
    let severity = match r.num() {
        1 => Severity::Error,
        2 => Severity::Warning,
        _ => unreachable!(),
    };
    Diagnostic {
        id,
        class,
        severity,
        message: text(r),
        range: optional(r, range),
        lost: optional(r, text),
        expected: optional(r, text),
        actual: optional(r, text),
        related: list(r, 22, |r| {
            assert_eq!(r.num(), 12);
            Related {
                range: range(r),
                note: text(r),
            }
        }),
        host_fact: optional(r, |r| {
            assert_eq!(r.num(), 13);
            HostFact {
                host: text(r),
                fact: text(r),
            }
        }),
        fixes: list(r, 24, fix),
        doc: text(r),
        consequences: list(r, 20, diagnostic),
    }
}

fn transfer<T>(s: &[u8], code: u32, f: fn(&mut Reader) -> T) -> Option<Vec<T>> {
    let mut t = vec![0; (s.len() + 128).min(32768)];
    let mut b = vec![0; s.len() + 128];
    let mut dst = vec![0; s.len() + 128];
    loop {
        match k::xcli_fix_decode(s, code, &mut t, &mut b, &mut dst).unwrap() {
            -1 => {
                t.resize(t.len() * 2, 0);
                if b.len() < s.len() * 2 + 128 {
                    b.resize(b.len() * 2, 0);
                }
            }
            0 => return None,
            size => {
                let n = usize::try_from(size).unwrap();
                if n > dst.len() {
                    dst.resize(n, 0);
                    continue;
                }
                let mut r = Reader(&dst[..n]);
                let items = list(&mut r, code as usize, f);
                assert!(r.0.is_empty());
                return Some(items);
            }
        }
    }
}

pub(super) fn records(s: &[u8]) -> Option<Vec<Diagnostic>> {
    transfer(s, 20, diagnostic)
}
pub(super) fn arguments(s: &[u8]) -> Vec<String> {
    transfer(s, 29, text).unwrap()
}
