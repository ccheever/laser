use exact_toolchain::{
    catalog::VerifiedCatalog,
    cohort::{CatalogPartPin, CatalogReleasePin, CatalogReleaseStatus},
};
use serde_json::json;

fn catalog(i: usize) -> VerifiedCatalog {
    let id = if i % 2 == 0 { 0 } else { u64::MAX };
    let count = i % 3;
    let releases = (0..count)
        .map(|j| CatalogReleasePin {
            sequence: id.wrapping_sub(j as u64),
            signed_at: 21,
            commit: if j == 0 {
                "abcλδε🦀α1234X".into()
            } else {
                "short".into()
            },
            version: if j == 0 {
                None
            } else {
                Some("quoted\"version".into())
            },
            status: if (i + j) % 2 == 0 {
                CatalogReleaseStatus::Active
            } else {
                CatalogReleaseStatus::Withdrawn
            },
            record_sha256: "rec\\\n".into(),
            core_sha256: "0123456789abcdef".into(),
            core_bytes: id,
            parts: (0..(i + j) % 3)
                .map(|k| {
                    (
                        format!("part {k}λ"),
                        CatalogPartPin {
                            sha256: "p\t\"".into(),
                            archive_bytes: id.wrapping_add(k as u64),
                        },
                    )
                })
                .collect(),
        })
        .collect();
    VerifiedCatalog {
        domain: "d\nλ".into(),
        channel: "β\"".into(),
        target: "mac".into(),
        root_version: id,
        head_sequence: 93,
        head_targets_sha256: "sha".into(),
        issued_at: 22,
        expires_at: id,
        pages_fetched: i,
        has_more_pages: i % 2 == 0,
        releases,
    }
}

fn main() {
    #[cfg(typed)]
    generated();
    #[cfg(not(typed))]
    for i in 0..6 {
        let c = catalog(i);
        println!("{}", json!([serde_json::to_string(&c).unwrap(), c.text()]));
    }
}

#[cfg(typed)]
mod parse;
#[cfg(typed)]
use exact_op::Outcome;
#[cfg(typed)]
use parse::Reader;
#[cfg(typed)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
#[cfg(typed)]
include!("catalog_adapter.rs");

#[cfg(typed)]
fn generated() {
    let mut x = 0xba29056719466d3du64;
    let mut draw = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    for i in 0..1_000_000 {
        let mut c = catalog(draw() as usize);
        c.head_sequence = draw();
        c.domain = format!("{}\t{}", c.domain, draw());
        for r in &mut c.releases {
            r.core_bytes = draw();
            r.commit = "λ\n\"𐀀\\".repeat((draw() % 8) as usize);
            r.sequence = draw();
            if draw() % 2 == 0 {
                r.version = Some(String::new());
            }
        }
        let step = 7 + i % 6;
        let (packet, reply) = catalog_result(step, &c);
        let mut info = [0; 9];
        let span = commit_provider(step, reply, &packet, &mut info);
        assert_eq!(&info[6..8], &[1, 0]);
        let value = published(packet, span);
        assert_eq!(value.text, c.text());
        assert_eq!(value.result, json!(c));
    }
    println!("1000000");
}
