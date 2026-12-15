//! Watch admission through the K profile library.
use crate::manifest::WatchEntry;
use crate::{CompileError, profile_view::View};
use contract_lower::CaptureSites;
use contract_syntax::File;
use exact_kernel_style::{PropId, StyleId};
use exact_plan::Plan;
use std::path::Path;

/// Whether the driver draws this style row.
pub fn admits(row: StyleId) -> bool {
    cli_k::cli_watch_admits(row.bit()).unwrap() != 0
}
/// Whether the driver draws this property.
pub fn admits_prop(row: PropId) -> bool {
    cli_k::cli_watch_admits_prop(row as u32).unwrap() != 0
}
/// Check a whole syntax file in source order.
pub fn check(file: &File) -> Result<(), Vec<CompileError>> {
    let v = View::file(file, 4);
    v.run("watch", |dst| cli_k::cli_watch_check(&v.data, dst).unwrap())
}

type ResultWithSites = Result<(Plan, Option<crate::SourceMap>), Vec<CompileError>>;
/// Compile a watch entry under the application root.
pub fn compile_watch(app: &Path, entry: &WatchEntry) -> Result<Plan, Vec<CompileError>> {
    drive(app, entry, None, None).map(|r| r.0)
}
pub(crate) fn compile_watch_with_sites(
    app: &Path,
    entry: &WatchEntry,
    capture: CaptureSites,
) -> ResultWithSites {
    drive(app, entry, Some(capture), None)
}
pub(crate) fn compile_loaded_watch(
    app: &Path,
    entry: &WatchEntry,
    capture: CaptureSites,
    file: File,
    sources: crate::sources::Sources,
) -> ResultWithSites {
    drive(app, entry, Some(capture), Some((file, sources)))
}

// All operation identities and handles are scoped to this synchronous call.
fn drive(
    app: &Path,
    entry: &WatchEntry,
    capture: Option<CaptureSites>,
    mut graph: Option<(File, crate::sources::Sources)>,
) -> ResultWithSites {
    let loaded = graph.is_some() as u32;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let paths = crate::profile_view::loan(|dst| {
        cli_k::cli_watch_paths(app.as_os_str().as_bytes(), entry.source.as_bytes(), dst).unwrap()
    });
    let split = 4 + crate::profile_view::word(&paths);
    let path = Path::new(OsStr::from_bytes(&paths[4..split])).to_owned();
    let manifest = Path::new(OsStr::from_bytes(&paths[split..]));
    let mut source = None;
    let mut root = None;
    let mut result = None;
    let mut error = None;
    let mut history = vec![];
    loop {
        let mut request = [0; 10];
        let status = if let Some(c) = capture {
            cli_k::cli_compile_watch_with_sites(1, 1, capture_id(c), loaded, &history, &mut request)
        } else {
            cli_k::cli_compile_watch(1, 1, &history, &mut request)
        }
        .unwrap();
        match status {
            0 => return Ok(result.unwrap()),
            1 => return Err(error.unwrap()),
            4 => {}
            _ => panic!("rejected callback history {status}"),
        }
        let completion = (|| -> Result<(), Vec<CompileError>> {
            match request[3] {
                21 => source = Some(crate::read_source(&path).map_err(|e| vec![e])?),
                22 => root = Some(crate::app_root(manifest)?),
                23 => {
                    graph = Some(crate::sources::load(
                        &path,
                        source.as_deref().unwrap(),
                        root.as_ref().unwrap(),
                    )?)
                }
                24 => {
                    let (file, sources) = graph.as_ref().unwrap();
                    let v = View::file(file, 4);
                    v.run("watch", |dst| {
                        cli_k::cli_compile_loaded_watch(
                            &v.data,
                            entry.component.as_bytes(),
                            entry.source.as_bytes(),
                            dst,
                        )
                        .unwrap()
                    })
                    .map_err(|errors| {
                        errors
                            .into_iter()
                            .map(|mut e| {
                                if cli_k::cli_watch_origin(&v.data, e.id.as_bytes()).unwrap() == 3 {
                                    e.file = Some(path.clone().into_boxed_path());
                                    e
                                } else {
                                    sources.resolve(e)
                                }
                            })
                            .collect::<Vec<_>>()
                    })?;
                }
                25 => {
                    let (file, sources) = graph.take().unwrap();
                    let c = match request[4] {
                        0 => CaptureSites::None,
                        1 => CaptureSites::Mapped,
                        2 => CaptureSites::WithOmissions,
                        3 => CaptureSites::Admission,
                        4 => CaptureSites::Verification,
                        5 => CaptureSites::Selection,
                        b @ (6 | 7) => CaptureSites::Publication { omissions: b == 7 },
                        _ => unreachable!(),
                    };
                    let profile = match request[6] {
                        1 => contract_lower::Profile::Web,
                        _ => unreachable!(),
                    };
                    result = Some(crate::compile_loaded(
                        &path,
                        root.as_ref().unwrap(),
                        file,
                        sources,
                        c,
                        request[5] != 0,
                        profile,
                        None,
                    )?);
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        history.extend_from_slice(&request[..4]);
        history.push(completion.is_err() as u32);
        error = completion.err();
    }
}

fn capture_id(c: CaptureSites) -> u32 {
    match c {
        CaptureSites::None => 0,
        CaptureSites::Mapped => 1,
        CaptureSites::WithOmissions => 2,
        CaptureSites::Admission => 3,
        CaptureSites::Verification => 4,
        CaptureSites::Selection => 5,
        CaptureSites::Publication { omissions } => 6 + omissions as u32,
    }
}
