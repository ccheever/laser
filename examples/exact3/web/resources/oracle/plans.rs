// Added only as a separate test module beside the original unedited modules.
use crate::{plan::Plan, resource};
use exact_kernel_style::{PropId, PropList, PropValue};
use std::{io::Write, path::Path};

fn hex(s: &str) -> String {
    s.as_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn web_resources_harvest() {
    let mut out = std::fs::File::create(std::env::var_os("RESOURCE_VECTORS").unwrap()).unwrap();
    let web = Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture");
    for name in [
        "feed/app",
        "requests/reuse",
        "src3-items/app",
        "src3-constructors/app",
        "state-inputs/app",
        "dialog-command/app",
        "app",
    ] {
        let compiled = contract::compile_path(&web.join(format!("{name}.contract"))).unwrap();
        let p = &Plan::new(&compiled);
        let scoped = crate::projection::nodes::scoped_ids(p);
        for flat in [false, true] {
            let value = resource::each_runtime(p, resource::RUNTIME, flat).unwrap();
            writeln!(
                out,
                "each\t{name}\t{}\t{}\t{}",
                flat as u8,
                scoped as u8,
                hex(&value)
            )
            .unwrap();
        }
        let uses = !p.component_uses.is_empty();
        let joined = crate::routes::joined(p);
        let indexed = crate::expr::indexed(p);
        let scoped = crate::bindings::scoped(p);
        let framed = p.component_def_frames.iter().any(|f| f.slots.len > 0);
        let owned = p.slots.iter().any(|s| s.owner.is_some());
        let delayed = p
            .slots
            .iter()
            .any(|s| s.owner.is_some() && resource::sources::delayed(p, s));
        for instances in [false, true] {
            for session in [false, true] {
                let result = resource::repeat_keys_qualified(p, instances, session);
                let bits = [
                    instances, session, uses, joined, indexed, scoped, framed, owned, delayed,
                ]
                .map(|v| if v { '1' } else { '0' })
                .iter()
                .collect::<String>();
                writeln!(out, "keys\t{name}\t{bits}\t{result}").unwrap();
            }
        }
        for r in p.resources.iter() {
            let s = p.str(r.source);
            writeln!(
                out,
                "quote\t{name}\t{}\t{}",
                hex(s),
                hex(&resource::quote(s))
            )
            .unwrap();
        }
    }
    for s in [
        "",
        "</script>",
        "\u{0}a\u{1f}",
        "\u{2028}𐐀\u{2029}",
        "<ScRiPt><!--&",
        "a\"b\\c\r\n",
    ] {
        writeln!(
            out,
            "quote\tboundary\t{}\t{}",
            hex(s),
            hex(&resource::quote(s))
        )
        .unwrap();
    }
    for role in ["button", "heading"] {
        for n in [-1, 0, 1, 2, 3, 4, 5, 6, 7, i64::MAX] {
            let mut props = PropList::default();
            props.set(PropId::AccessibilityRole, PropValue::Str(role.into()));
            props.set(PropId::AccessibilityHeadingLevel, PropValue::Int(n));
            let (status, answer) = match crate::projection::heading_tag(&props) {
                Ok(s) => (0, s.unwrap_or_default()),
                Err(e) => (-6, e),
            };
            writeln!(out, "heading\t{role}\t{n}\t{status}\t{}", hex(&answer)).unwrap();
        }
    }
    harvest_headings(&mut out);
}

include!("plan_headings.rs");
