use std::path::{Path, PathBuf};
mod contract_syntax {
    #[derive(Copy, Clone)]
    pub struct Span {
        pub source_id: u32,
    }
}
use contract_syntax::Span;

struct Related {
    span: Span,
    file: Option<PathBuf>,
}
struct CompileError {
    span: Span,
    file: Option<Box<Path>>,
    related: Vec<Related>,
}
struct Sources {
    paths: Vec<PathBuf>,
    digests: Vec<String>,
    homes: Vec<Option<String>>,
}
include!("source_methods.rs");

fn main() {
    let source = Sources {
        paths: vec!["10".into(), "20".into()],
        digests: vec!["30".into(), "31".into()],
        homes: vec![None, Some("4".into())],
    };
    let a = Span { source_id: 0 };
    let b = Span { source_id: 1 };
    let error = source.resolve(CompileError {
        span: b,
        file: Some(PathBuf::from("99").into_boxed_path()),
        related: vec![
            Related {
                span: a,
                file: None,
            },
            Related {
                span: Span { source_id: 99 },
                file: Some("77".into()),
            },
        ],
    });
    let missing = u32::MAX.to_string();
    let mut trace = vec![
        error.file.unwrap().display().to_string(),
        error.related[0]
            .file
            .as_ref()
            .unwrap()
            .display()
            .to_string(),
        error.related[1]
            .file
            .as_ref()
            .unwrap()
            .display()
            .to_string(),
    ];
    for (i, (path, digest)) in source.digested().enumerate() {
        trace.push(path.display().to_string());
        trace.push(digest.to_string());
        trace.push(source.home(i).unwrap_or(&missing).to_string());
    }
    for (i, id) in trace.iter().enumerate() {
        println!("const CLI_SRC_{i}: u32={id}");
    }
}
