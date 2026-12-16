// Inputs supplied by the compiler, source and grants groups. The bodies
// under comparison are spliced verbatim by private.py after these loans.
use contract::{CompileError, WEB_FIX, web_auth};
use contract_syntax::Span;
use std::path::Path;
impl Manifest {
    fn auth(&self) -> Result<Option<contract::AuthManifest>, String> {
        contract::Manifest {
            json: self.json.clone(),
            ..Default::default()
        }
        .auth()
    }
    fn web_account_refusal(v: &Value) -> Option<(String, &'static str)> {
        contract::Manifest::web_account_refusal(v)
    }
    fn read(path: &Path) -> Result<contract::Manifest, String> {
        contract::Manifest::read(path)
    }
}
mod exact_plan {
    pub struct Plan(pub Option<String>);
    impl Plan {
        pub fn account_call(&self) -> Option<&str> {
            self.0.as_deref()
        }
    }
}
struct Resource {
    source: String,
    span: Span,
}
struct Component {
    resources: Vec<Resource>,
    span: Span,
}
#[derive(Clone, Copy)]
struct Partition {
    span: Span,
}
struct Collection {
    partition: Option<Partition>,
}
pub struct File {
    components: Vec<Component>,
    sources: Vec<(String, Span)>,
    collections: Vec<Collection>,
    usage: Option<Span>,
}
impl File {
    fn collections(&self) -> &[Collection] {
        &self.collections
    }
}
mod contract_lower {
    pub fn header_secrets(s: &(String, super::Span)) -> Option<(&str, super::Span)> {
        Some((&s.0, s.1))
    }
}
pub mod grants {
    use super::*;
    pub use exact_data_seam::grants::{parse, validate};
    pub(super) fn kept_names(root: &Path) -> Vec<String> {
        root.to_str()
            .unwrap()
            .split(',')
            .map(String::from)
            .collect()
    }
    pub(super) fn source_use(file: &File, _: &str, _: bool) -> Option<Span> {
        file.usage
    }
}
pub mod sources {
    use super::*;
    pub struct Sources;
    impl Sources {
        pub fn path(&self, _: Span) -> &Path {
            Path::new("source")
        }
        pub fn resolve(&self, mut e: CompileError) -> CompileError {
            e.file = Some(Path::new("source").into());
            e
        }
    }
}
pub fn account(op: u32, v: Value) -> Value {
    let plan = exact_plan::Plan(v["call"].as_str().map(String::from));
    let span = |n| Span::point(n, 1);
    let list = |key: &str| v[key].as_array().cloned().unwrap_or_default();
    let file = File {
        components: std::iter::once(Component {
            resources: vec![],
            span: span(v["root_span"].as_u64().unwrap_or(0) as u32),
        })
        .chain(list("children").iter().map(|child| {
            Component {
                resources: child
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| Resource {
                        source: r[0].as_str().unwrap().into(),
                        span: Span::at(
                            r[1].as_u64().unwrap() as u32,
                            1,
                            1,
                            r[2].as_u64().unwrap() as u32,
                        ),
                    })
                    .collect(),
                span: span(3),
            }
        }))
        .collect(),
        sources: list("headers")
            .iter()
            .map(|row| {
                (
                    row[0].as_str().unwrap().to_string(),
                    span(row[1].as_u64().unwrap() as u32),
                )
            })
            .collect(),
        collections: list("partitions")
            .iter()
            .map(|row| Collection {
                partition: row.as_u64().map(|n| Partition {
                    span: span(n as u32),
                }),
            })
            .collect(),
        usage: v["usage"].as_u64().map(|n| span(n as u32)),
    };
    let m = Manifest { json: v.clone() };
    let input = Path::new("input");
    let result: Vec<CompileError> = match op {
        28 => Manifest::web_account_of(&plan, Some(&v), input)
            .into_iter()
            .collect(),
        29 => {
            let root = std::env::temp_dir().join(format!("mf-child-{}", std::process::id()));
            std::fs::create_dir_all(&root).unwrap();
            if let Some(auth) = v.get("auth") {
                std::fs::write(
                    root.join("app.json"),
                    json!({"app":{"id":"a.b.c","name":"A"},"name":"A","auth":auth}).to_string(),
                )
                .unwrap();
            }
            let value = missing_imported_account(&root, &file);
            std::fs::remove_dir_all(&root).unwrap();
            value.into_iter().collect()
        }
        _ => {
            let kept = list("kept")
                .iter()
                .map(|v| v.as_str().unwrap().to_string())
                .collect::<Vec<_>>()
                .join(",");
            check_build(
                input,
                Path::new(&kept),
                &file,
                &plan,
                Some(&m),
                &sources::Sources,
            )
            .err()
            .unwrap_or_default()
        }
    };
    Value::Array(
        result
            .into_iter()
            .map(|e| json!([e.pass, e.id, e.message, e.span.line, e.file]))
            .collect(),
    )
}
