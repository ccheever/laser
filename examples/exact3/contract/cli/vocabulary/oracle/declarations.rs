// Source inventory for the immutable dependency tables. Never used by a K build.
use contract_lower::{
    tags::{self, AttrTarget::*},
    vocab as v,
};
use exact_kernel_style::{generated::*, StyleId};
use serde_json::json;
fn main() {
    let mut tags = vec![];
    for (n, t) in v::tags() {
        tags.push(json!([
            n,
            t.node_type.name(),
            t.positional.map(|p| p.name()),
            v::tag_note(n),
            t.fixed_styles
                .iter()
                .map(|(r, v)| (r.name(), v))
                .collect::<Vec<_>>(),
            t.fixed_props
                .iter()
                .map(|(r, v)| (r.name(), v))
                .collect::<Vec<_>>()
        ]));
    }
    let mut attrs = vec![];
    let mut rows = std::collections::BTreeMap::new();
    let mut records = std::collections::BTreeSet::new();
    let file = contract_syntax::parse("component G\n  view\n    column\n").unwrap();
    let shapes = contract_types::check_declarations(&file, None).unwrap();
    let mut attrs_src = v::attrs();
    let listed = attrs_src.len();
    for n in [
        "decoding",
        "loading",
        "fetchpriority",
        "::placeholder color",
        ":active background-color",
        ":active color",
        ":active cursor",
        ":active opacity",
        ":active scale",
    ] {
        if !attrs_src.iter().any(|(key, _)| *key == n) {
            attrs_src.push((n, tags::attr(n).unwrap()));
        }
    }
    for (n, a) in attrs_src {
        let record = contract_types::event_record(n);
        if let Some(r) = record {
            records.insert(r);
        }
        let (kind, data) = match a {
            Styles(_) | Flex | Shorthand => {
                let (kind, rs) = match a {
                    Styles(s) => ("style", s),
                    Flex => (
                        "flex",
                        &[StyleId::FlexGrow, StyleId::FlexShrink, StyleId::FlexBasis][..],
                    ),
                    _ => ("shorthand", v::shorthand_rows(n)),
                };
                for &r in rs {
                    rows.insert(
                        r.name(),
                        json!([
                            v::codec(r),
                            v::default(r),
                            v::authored_names(r),
                            r.refused_enum_names(),
                            v::takes_roles(r),
                            v::style_hosts(r)
                                .iter()
                                .map(|e| (e.host, e.on, e.none, e.why))
                                .collect::<Vec<_>>()
                        ]),
                    );
                }
                (kind, json!(rs.iter().map(|r| r.name()).collect::<Vec<_>>()))
            }
            Prop(p) | InvertedBoolProp(p) => (
                if matches!(a, Prop(_)) {
                    "prop"
                } else {
                    "inverted-prop"
                },
                json!([p.name(), format!("{:?}", tags::prop_ty(p)), v::accepts(p)]),
            ),
            Handler(e) => (
                "handler",
                json!([
                    e,
                    contract_types::handler_signature(n),
                    contract_types::handler_parameters(n, None)
                        .iter()
                        .map(|(k, t)| (k, t.to_string()))
                        .collect::<Vec<_>>()
                ]),
            ),
            Surface => ("surface", json!([])),
            DataTransfer => ("record", json!(v::TRANSFER_FIELDS.map(|(_, p)| p.name()))),
            MediaMetadata => ("record", json!([])),
        };
        attrs.push(json!([n, kind, data, v::screen_lock_note(n), record]));
    }
    records.extend(["InputEvent", "MarkdownSelection", "FrameNavigation"]);
    let events = records
        .iter()
        .map(|n| {
            (
                n,
                shapes
                    .map
                    .get(*n)
                    .into_iter()
                    .flatten()
                    .map(|(k, v)| (k, v.to_string()))
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let compile = v::COMPILE_ATTRS
        .iter()
        .map(|a| (a.name, a.accepts, a.only, a.note))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"listed":listed,"resize":contract_types::handler_signature("resize"),"tags":tags,"attrs":attrs,"rows":rows,"events":events,"compile":compile,
     "commands":contract_syntax::HOST_COMMANDS,"renamed":v::renamed(),"html":v::html_tags(),"head":tags::HEAD_FIELDS,
     "context":v::CONTEXTUAL,"symbols":SYMBOL_ROLES,"buttons":BUTTON_STYLES,"roles":v::color_roles(),
     "transition":v::transition_properties(),"module":v::MODULE_NOTE,"data":v::DATA_NOTE,
     "transform":v::BOX_TRANSFORM_REFUSAL,"button":v::BUTTON_DEFAULT_NOTE,
     "reachstart":v::collection_edge_refusal("reachstart"),"reachend":v::collection_edge_refusal("reachend")})
    );
}
