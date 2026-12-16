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

fn update_result(op: usize, u: ::exact_toolchain::Update) -> (Outcome, u32) {
    let mut buf = vec![0; 512];
    let mut reply = k::XcliProviderSuccess::default();
    let status = match u.status {
        ::exact_toolchain::Status::Current => 0,
        ::exact_toolchain::Status::Available => 1,
        ::exact_toolchain::Status::Updated => 2,
    };
    loop {
        let n = k::xcli_update_success(
            op as u32,
            status,
            u.previous.as_bytes(),
            u.toolchain.as_bytes(),
            u.commit.as_bytes(),
            u.sequence,
            u.head_age_seconds,
            u.head_future_seconds,
            u.head_age_warning,
            &mut buf,
            &mut reply,
        )
        .unwrap();
        if n == -1 {
            let size = buf.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(size > buf.len());
            buf.resize(size, 0);
            continue;
        }
        assert_eq!(op, reply.step as usize);
        let mut r = Reader(&buf[reply.result as usize..usize::try_from(n).unwrap()]);
        let len = r.num();
        let result = serde_json::from_slice(r.take(len)).unwrap();
        assert_eq!(reply.text as usize, reply.result as usize + len + 4);
        let value = Outcome::new(result, r.text());
        assert!(r.0.is_empty());
        return (value, reply.head_age_warning);
    }
}

fn catalog_result(step: usize, c: &::exact_toolchain::catalog::VerifiedCatalog) -> Outcome {
    let mut state = [0u32; 7];
    let mut packet = vec![0; 256];
    let mut text = vec![0; 128];
    let mut reply = k::XcliProviderSuccess::default();
    let mut append = |op: u32,
                      count: usize,
                      flag: bool,
                      present: bool,
                      a: &str,
                      b: &str,
                      key: &str,
                      h: &str,
                      numbers: [u64; 5]| {
        loop {
            let n = k::xcli_catalog_append(
                op,
                step as u32,
                count.try_into().unwrap(),
                flag,
                present,
                a.as_bytes(),
                b.as_bytes(),
                key.as_bytes(),
                h.as_bytes(),
                &numbers,
                &mut state,
                &mut packet,
                &mut text,
                &mut reply,
            )
            .unwrap();
            if n == 0 {
                break;
            }
            assert_eq!(n, -1);
            let cap = packet.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(cap > packet.len());
            packet.resize(cap, 0);
            text.resize(cap, 0);
        }
    };
    append(
        0,
        c.releases.len(),
        c.has_more_pages,
        false,
        &c.domain,
        &c.channel,
        &c.target,
        &c.head_targets_sha256,
        [
            c.root_version,
            c.head_sequence,
            c.issued_at,
            c.expires_at,
            c.pages_fetched as u64,
        ],
    );
    for release in &c.releases {
        append(
            1,
            release.parts.len(),
            matches!(
                release.status,
                ::exact_toolchain::cohort::CatalogReleaseStatus::Withdrawn
            ),
            release.version.is_some(),
            &release.commit,
            release.version.as_deref().unwrap_or_default(),
            &release.record_sha256,
            &release.core_sha256,
            [
                release.sequence,
                release.signed_at,
                release.core_bytes,
                0,
                0,
            ],
        );
        for (name, part) in &release.parts {
            append(
                2,
                0,
                false,
                false,
                name,
                &part.sha256,
                "",
                "",
                [part.archive_bytes, 0, 0, 0, 0],
            );
        }
    }
    append(3, 0, false, false, "", "", "", "", [0; 5]);
    assert_eq!(reply.step as usize, step);
    let mut r = Reader(&packet[reply.result as usize..state[0] as usize]);
    let n = r.num();
    let result = serde_json::from_slice(r.take(n)).unwrap();
    let value = Outcome::new(result, r.text());
    assert!(r.0.is_empty());
    value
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
            let cap = packet.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(cap > packet.len());
            packet.resize(cap, 0);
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
                let (outcome, age) = update_result(op, u);
                info[7] = age;
                outcome
            }),
            7..=12 => {
                let anchor = match op {
                    7 | 10 => &request.cwd,
                    8 | 11 => &env,
                    9 | 12 => root.as_ref().unwrap(),
                    _ => unreachable!(),
                };
                exact_toolchain::catalog::list_releases(&origin, anchor, op >= 10, false)
                    .map(|c| catalog_result(op, &c))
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
