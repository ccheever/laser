use crate::CompileError;
use cli_k as k;
use contract_syntax::{Expanded, File, PropertyDecl, TestDecl};
use std::path::{Path, PathBuf};

#[path = "steps.rs"]
mod steps;

/// Return the declarations of the parsed file.
pub fn properties(src: &str) -> Result<Vec<PropertyDecl>, CompileError> {
    let file = contract_syntax::parse(src);
    match k::cli_properties(file.is_ok(), 0, 1).unwrap() {
        0 => Ok(file.unwrap().properties),
        1 => Err(file.unwrap_err().into()),
        _ => unreachable!(),
    }
}

type Loaded = Result<(File, Expanded), Vec<CompileError>>;
type Entry = fn(u32, u32, &[u32]) -> Result<u32, k::LaserError>;
enum Output {
    File(File, Expanded),
    Reads,
    Suggestions(Vec<contract_analyze::SuggestionCheck>),
}
fn dispatch(
    input: &Path,
    props: &[PropertyDecl],
    entry: Entry,
) -> Result<Output, Vec<CompileError>> {
    let mut path = input.to_path_buf();
    let mut text = None;
    let mut loaded = None;
    let mut expanded = None;
    let mut log = vec![];
    let mut errors = vec![];
    let mut answer = None;
    loop {
        let op = entry(1, 1, &log).unwrap();
        let result: Result<(), Vec<CompileError>> = match op {
            40 => input.canonicalize().map(|p| path = p).map_err(|_| vec![]),
            41 => crate::read_source(&path)
                .map(|s| text = Some(s))
                .map_err(Vec::from),
            42 => crate::sources::load(
                &path,
                text.as_ref().unwrap(),
                path.parent().unwrap_or(Path::new(".")),
            )
            .map(|p| loaded = Some(p)),
            43 => contract_lower::check_collection_port(&loaded.as_ref().unwrap().0)
                .map_err(|e| vec![e.into()]),
            44 | 45 => {
                let expand = if op == 44 {
                    contract_syntax::expand
                } else {
                    contract_syntax::inline::expand_for_verification
                };
                expand(&loaded.as_ref().unwrap().0)
                    .map(|p| expanded = Some(p))
                    .map_err(|e| vec![e.into()])
            }
            46 => {
                let reads = contract_analyze::check_properties(
                    &expanded.as_ref().unwrap().root,
                    &loaded.as_ref().unwrap().0.fns,
                    props,
                );
                answer = Some(Output::Reads);
                if reads.is_empty() {
                    Ok(())
                } else {
                    Err(reads.into_iter().map(Into::into).collect())
                }
            }
            47 => {
                answer = Some(Output::Suggestions(contract_analyze::check_suggestions(
                    expanded.as_ref().unwrap(),
                    &loaded.as_ref().unwrap().0,
                    props,
                )));
                Ok(())
            }
            48 => {
                return Err(errors
                    .into_iter()
                    .map(|e| loaded.as_ref().unwrap().1.resolve(e))
                    .collect());
            }
            0 => {
                return Ok(
                    answer.unwrap_or_else(|| Output::File(loaded.unwrap().0, expanded.unwrap()))
                );
            }
            1 => return Err(errors),
            _ => panic!("unexpected property request {op}"),
        };
        log.extend([1, 1, (log.len() / 5) as u32, op, u32::from(result.is_err())]);
        if let Err(e) = result {
            errors = e
        }
    }
}
/// Load the development expansion.
pub fn load_program(path: &Path) -> Loaded {
    match dispatch(path, &[], k::cli_load_program)? {
        Output::File(f, e) => Ok((f, e)),
        _ => unreachable!(),
    }
}
/// Omit callers from the expansion.
pub fn load_program_for_verification(path: &Path) -> Loaded {
    match dispatch(path, &[], k::cli_load_program_for_verification)? {
        Output::File(f, e) => Ok((f, e)),
        _ => unreachable!(),
    }
}
/// Check all property reads.
pub fn check_properties_path(path: &Path, props: &[PropertyDecl]) -> Result<(), Vec<CompileError>> {
    match dispatch(path, props, k::cli_check_properties_path)? {
        Output::Reads => Ok(()),
        _ => unreachable!(),
    }
}
/// Check observed suggestions.
pub fn check_suggestions_path(
    path: &Path,
    props: &[PropertyDecl],
) -> Result<Vec<contract_analyze::SuggestionCheck>, Vec<CompileError>> {
    match dispatch(path, props, k::cli_check_suggestions_path)? {
        Output::Suggestions(c) => Ok(c),
        _ => unreachable!(),
    }
}
/// Resolve launch inheritance.
pub fn tests(src: &str) -> Result<Vec<TestDecl>, CompileError> {
    let mut file = contract_syntax::parse(src)?;
    contract_lower::check_collection_port(&file)?;
    let mut rows = Vec::new();
    let mut text = Vec::new();
    let mut ends = Vec::new();
    for step in &file.launch {
        steps::push(step, &mut text, &mut rows);
    }
    for test in &file.tests {
        for step in &test.steps {
            steps::push(step, &mut text, &mut rows);
        }
        ends.push((rows.len() / 4).try_into().unwrap());
    }
    let launch = file.launch.len();
    let mut offsets = vec![0; ends.len()];
    let mut order = vec![0; rows.len() / 4];
    let used = loop {
        let n = k::cli_tests_batch(
            &text,
            &rows,
            launch.try_into().unwrap(),
            &ends,
            &mut offsets,
            &mut order,
        )
        .unwrap();
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        let next = order.len().saturating_mul(2).min(u32::MAX as usize);
        assert!(next > order.len());
        order.resize(next, 0);
    };
    let mut first = 0;
    let mut base = launch;
    for (test, end) in file.tests.iter_mut().zip(offsets) {
        let after = base + test.steps.len();
        test.steps = order[first..end as usize]
            .iter()
            .map(|&key| {
                let i = key as usize;
                if i < launch {
                    file.launch[i].clone()
                } else {
                    test.steps[i - base].clone()
                }
            })
            .collect();
        first = end as usize;
        base = after;
    }
    assert_eq!(used, first);
    Ok(file.tests)
}
/// Select the standalone root.
pub fn standalone_root(src: &str) -> Result<Option<String>, CompileError> {
    let file = contract_syntax::parse(src)?;
    let root = file.components.first();
    match k::cli_standalone_root(
        file.components.len().try_into().unwrap(),
        root.map_or(0, |r| r.props.len().try_into().unwrap()),
    )
    .unwrap()
    {
        0 => Ok(None),
        1 => Ok(Some(root.unwrap().name.clone())),
        2 => {
            let r = root.unwrap();
            let mut text = vec![];
            let mut ends = vec![];
            for prop in &r.props {
                text.extend_from_slice(prop.name.as_bytes());
                ends.push(text.len().try_into().unwrap());
            }
            let mut dst = vec![0; 256 + r.name.len() + text.len() + 4 * ends.len()];
            let n = k::cli_root_props(r.name.as_bytes(), &text, &ends, &mut dst).unwrap();
            dst.truncate(n.try_into().unwrap());
            Err(CompileError {
                pass: "analyze",
                id: "analyze-root-props".into(),
                message: String::from_utf8(dst).unwrap(),
                span: r.props[0].span,
                file: None,
                related: Box::new([]),
            })
        }
        _ => unreachable!(),
    }
}
pub(crate) fn enclosing_app(dir: &Path) -> Option<PathBuf> {
    let mut cursor = dir;
    loop {
        match k::cli_enclosing_app(
            cursor.join("app.contract").is_file(),
            cursor.parent().is_some(),
        )
        .unwrap()
        {
            0 => return None,
            1 => return Some(cursor.to_path_buf()),
            2 => cursor = cursor.parent().unwrap(),
            _ => unreachable!(),
        }
    }
}
