// The release oracle aborts on panic. Run each case as its own process
// and record only the payload, independent of the compiler's location text.
use exact_js_value::{declared, json::Json};
use exact_plan::{TypeKind, builder::PlanBuilder};

pub fn probe(case: &str) {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("payload {}", info.payload_as_str().unwrap_or("<unknown>"));
        std::process::exit(101);
    }));
    let mut builder = PlanBuilder::new(0, 0);
    let ty = builder.string_enum(&["ok".into(), "new".into()]);
    let source = builder.source("demo", &[], ty);
    builder.fetch(source, "GET", "url", "url", &[], &[], "graphql", "", "/x");
    let mut p = builder.plan().clone();
    let mut row = p.fetches[0].clone();
    let mut body = r#"{"x":"other"}"#;
    let i = ty.0 as usize;
    let start = p.types[i].fields.start as usize;
    match case {
        "edit" => {
            let mut value = Json::from(false);
            value["x"] = Json::Null;
            return;
        }
        "source" => {
            row.source.0 = u32::MAX;
            body = "[";
        }
        "source_name" => p.sources[row.source.0 as usize].name.0 = u32::MAX,
        "mode" | "syntax_before_mode" => {
            row.body.0 = u32::MAX;
            row.pointer.0 = u32::MAX - 1;
            if case == "syntax_before_mode" {
                body = "[";
            }
        }
        "path" | "graphql_before_path" => {
            row.pointer.0 = u32::MAX;
            if case == "graphql_before_path" {
                body = r#"{"errors":[{}]}"#;
            }
        }
        "name" | "match_before_name" => {
            p.types[i].name.0 = u32::MAX;
            if case == "match_before_name" {
                body = r#"{"x":"ok"}"#;
            }
        }
        "enum" | "match_before_enum" => {
            p.fields[start + 1].name.0 = u32::MAX;
            if case == "match_before_enum" {
                body = r#"{"x":"ok"}"#;
            }
        }
        "range" => p.types[i].fields.start = u32::MAX - 2,
        _ => unreachable!(),
    }
    match declared::project(&p, &row, ty, body.as_bytes()) {
        Ok(_) => println!("ok"),
        Err(declared::Error::Data(m, c)) => println!("{m} {c}"),
        _ => panic!("unexpected projection"),
    }
}
