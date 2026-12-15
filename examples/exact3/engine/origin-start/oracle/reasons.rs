#[path="data/cases.rs"] mod cases;
#[path = "start/support.rs"]
mod support;
#[path="data/tags.rs"] mod tags;
use exact_collection_door::OriginRefusal;
use exact_origin_start::{Retry, StartRefused, Why};
use exact_partition_writer::Refused;
use std::fmt::Write;

fn hex(s: &str) -> String {
    s.as_bytes().iter().fold(String::new(), |mut v, b| {
        write!(v, "{b:02x}").unwrap();
        v
    })
}
#[test]
fn harvest_reasons() {
    let mut rows = String::new();
    let mut all: Vec<_> = cases::inputs().into_iter().map(|(w, _, _)| w).collect();
    for r in [
        Refused::MigrationRequired,
        Refused::SourceMigrationRequired(7),
        Refused::NotServed,
        Refused::Origin(OriginRefusal::Descriptor),
        Refused::Partition(OriginRefusal::OtherApp {
            app: "app".into(),
            name: "c".into(),
        }),
    ] {
        all.push(Why::Store(r));
    }
    all.push(Why::Catalog("💡".into()));
    for why in all {
        let name = if matches!(&why,Why::Catalog(e) if e=="💡") {
            "olé"
        } else {
            "notes"
        };
        let refused = StartRefused {
            why,
            name: name.into(),
            path: "/private".into(),
        };
        let (k, f, c, s) = tags::tags(&refused.why);
        let (d, a) = tags::text(&refused.why);
        writeln!(
            rows,
            "{k}\t{f}\t{c}\t{s}\t{}\t{}\t{}\t{}\t{}",
            hex(name),
            hex(&d),
            hex(a),
            refused.retry() == Retry::Later,
            hex(&refused.to_string())
        )
        .unwrap();
    }
    std::fs::write(std::env::var_os("OST_REASONS").unwrap(), rows).unwrap();
}
