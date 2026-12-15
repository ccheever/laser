#![allow(dead_code)]
use serde_json::{json, Value as Json};
mod exact_plan {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum RoutePresentation {
        Push,
        Sheet,
        FullScreen,
        ModalOnCompact,
    }
}
mod exact_location {
    pub mod url {
        include!("url_items.rs");
    }
}
mod sanitize {
    include!("escape.rs");
}
mod resource {
    include!("quote.rs");
}
use resource::quote;
include!("codec_items.rs");
include!("rows.rs");
include!("spec.rs");

fn save(op: u8, packet: Packet, answer: impl AsRef<[u8]>) {
    use std::io::Write;
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(&[op]).unwrap();
    for data in [&packet.0[..], answer.as_ref()] {
        stdout
            .write_all(&(data.len() as u32).to_le_bytes())
            .unwrap();
        stdout.write_all(data).unwrap();
    }
}

fn sample(s: &CodecSpec) {
    save(0, pack_spec(s), emit_codec(s));
    save(
        1,
        pack_spec(s),
        serde_json::to_vec(&s.param_names()).unwrap(),
    );
    save(
        2,
        pack_spec(s),
        serde_json::to_vec(&s.all_query_names()).unwrap(),
    );
    save(
        3,
        pack_spec(s),
        [s.needs_encoder() as u8
            + 2 * s.has_route_scoped_queries() as u8
            + 4 * s.has_typed_params() as u8],
    );
}
fn main() {
    use exact_plan::RoutePresentation::*;
    let mut s = rich_codec_spec();
    sample(&s);
    let mut exprs = vec![
        s.guards[0].allow.clone(),
        GuardExpr::Or(vec![]),
        GuardExpr::And(vec![]),
        GuardExpr::StateSlot { slot: 123 },
        GuardExpr::ParamEq {
            name: "ü".into(),
            value: "</script>".into(),
        },
        GuardExpr::Not(Box::new(GuardExpr::QueryNe {
            name: "role".into(),
            value: "staff".into(),
        })),
    ];
    exprs.push(GuardExpr::Or(exprs.clone()));
    for e in exprs {
        save(4, pack_expr(&e), e.emit_js());
    }
    sample(&CodecSpec::default());
    s.routes[0].tab = true;
    s.routes[3].tab = true;
    s.routes[1].query_params[0].required = true;
    s.routes[1].query_params[1].identity = true;
    s.routes[1].query_params[1].default_value = "edit".into();
    s.routes[1].static_pages = Some(vec!["x".into(), "z".into()]);
    s.routes[1].presentation = Sheet;
    s.routes[2].presentation = FullScreen;
    s.routes[3].presentation = ModalOnCompact;
    s.routes[2].pattern = "/café/<a>/./more/:section".into();
    s.routes[2].name = "x-->\u{2028}\u{2029}".into();
    s.identity_queries.push("mode".into());
    s.shared_queries = vec!["q".into(), "tab".into(), "q".into()];
    s.has_splits = true;
    sample(&s);
    s.routes[2].notfound = true;
    sample(&s);
    s.routes.truncate(1);
    s.redirects.clear();
    s.guards.clear();
    s.routes[0].query_params.clear();
    s.identity_queries.clear();
    sample(&s);
    s.shared_queries.clear();
    sample(&s);
    s.routes[0].pattern = "/:x//:x/:last/".into();
    sample(&s);
    s.routes[0].pattern = "/plain".into();
    s.has_open_window = true;
    sample(&s);
}
