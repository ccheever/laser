use crate::{bridge::library as k, parse::Reader};
use exact_diag::{catalog, Applicability, Class, Diagnostic, Fix, Id, Severity};
use exact_op::{Outcome, Request};
use exact_toolchain::Refusal;
use std::path::PathBuf;

const OLD_HEAD: Id = Id {
    name: "toolchain.head-old",
    class: Class::Finding,
    severity: Severity::Error,
    title: "The signed head is older than three days",
};

fn diagnostic(r: &mut Reader, old: bool) -> Diagnostic {
    let name = r.text();
    let id = if old {
        assert_eq!(name, OLD_HEAD.name);
        OLD_HEAD
    } else {
        catalog::find(&name).unwrap().id
    };
    let mut finding = Diagnostic::new(id, r.text()).lost(r.text());
    let title = r.text();
    let count = r.num();
    finding = finding.fix(Fix::command(
        title,
        Applicability::None,
        (0..count).map(|_| r.text()),
    ));
    if r.num() != 0 {
        finding = finding.actual(r.text());
    }
    if old {
        finding.doc = r.text();
    }
    assert!(r.0.is_empty());
    finding
}

pub fn run(request: &Request) -> Outcome {
    let root = request.path("trust-root");
    let env = PathBuf::from(std::env::var_os("EXACT_TOOLCHAIN_TRUST_ROOT").unwrap_or_default());
    let origin = PathBuf::from(std::env::var_os("EXACT_TOOLCHAIN_ORIGIN").unwrap_or_default());
    let mut info = [
        request.flag("check") as u32,
        request.flag("releases") as u32,
        request.flag("all-pages") as u32,
        root.is_some() as u32,
        env.as_os_str().len() as u32,
        origin.as_os_str().len() as u32,
        0,
        0,
        0,
    ];
    let mut result = None;
    let mut error = Refusal::new("", "");
    let mut packet = vec![0; 512];
    loop {
        let n = k::xcli_update(
            &info,
            error.code.as_bytes(),
            error.reason.as_bytes(),
            error.remedy.as_deref().unwrap_or_default().as_bytes(),
            &mut packet,
        )
        .unwrap();
        if n == -1 {
            packet.resize(2 * packet.len(), 0);
            continue;
        }
        let mut r = Reader(&packet[..usize::try_from(n).unwrap()]);
        let op = r.num();
        if op == 0 {
            return Outcome::refused(vec![diagnostic(&mut r, false)]);
        }
        if op == 13 || op == 14 {
            let mut out: Outcome = result.unwrap();
            if op == 14 {
                out.findings.push(diagnostic(&mut r, true));
            }
            return out;
        }
        assert_eq!(info[6], 0);
        let completed = match op {
            5 | 6 => exact_toolchain::update(&request.cwd, &origin, op == 5).map(|u| {
                info[7] = u.head_age_warning as u32;
                Outcome::new(serde_json::json!(u), u.text())
            }),
            7..=12 => {
                let anchor = match op {
                    7 | 10 => &request.cwd,
                    8 | 11 => &env,
                    9 | 12 => root.as_ref().unwrap(),
                    _ => unreachable!(),
                };
                exact_toolchain::catalog::list_releases(&origin, anchor, op >= 10, false)
                    .map(|c| Outcome::new(serde_json::json!(c), c.text()))
            }
            _ => unreachable!(),
        };
        match completed {
            Ok(value) => {
                result = Some(value);
                info[6] = 1;
            }
            Err(e) => {
                error = e;
                info[6] = 2;
                info[8] = error.remedy.is_some() as u32;
            }
        }
    }
}
