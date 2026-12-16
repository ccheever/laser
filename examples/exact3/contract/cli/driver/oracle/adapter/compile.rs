use super::*;
use cli_k as k;

const NONE: u32 = u32::MAX;

fn run(
    mode: u32,
    path: u32,
    source: u32,
    mapped: bool,
    verification: bool,
    log: &[u32],
) -> [u32; 6] {
    let mut dst = [NONE; 6];
    let stage =
        k::cli_driver_compile(mode, path, source, mapped, verification, log, &mut dst).unwrap();
    assert_eq!(stage, dst[0]);
    dst
}

type Profile = fn(&[u32]) -> Result<u32, k::LaserError>;

pub(super) fn text(
    src: &str,
    entry: Option<Profile>,
    tier: Option<ComponentTier>,
) -> (Result<Plan, CompileError>, Vec<CompileError>) {
    let mut warnings = vec![];
    let mut log = vec![];
    let mut file = None;
    let mut error = None;
    let mut plan = None;
    loop {
        let stage = match entry {
            Some(profile) => profile(&log).unwrap(),
            None => run(0, NONE, 0, false, false, &log)[0],
        };
        let result: Result<(), CompileError> = match stage {
            12 => contract_syntax::parse(src)
                .map(|f| file = Some(f))
                .map_err(Into::into),
            13 => {
                contract_syntax::resolve_clock_timelines(file.as_mut().unwrap()).map_err(Into::into)
            }
            14 => params(file.as_mut().unwrap()),
            15 => vars(file.as_mut().unwrap()).map(drop),
            16 => sources::check_text_data_decls(file.as_ref().unwrap()),
            17 => match file.as_ref().unwrap().uses.first() {
                None => Ok(()),
                Some(u) => {
                    let mut names = Vec::new();
                    let mut ends = Vec::new();
                    for name in &u.names {
                        names.extend_from_slice(name.name.as_bytes());
                        ends.push(names.len().try_into().unwrap());
                    }
                    let mut dst = vec![0; names.len() + 2 * ends.len() + u.path.len() + 160];
                    let n = k::cli_driver_unresolved(&names, &ends, u.path.as_bytes(), &mut dst)
                        .unwrap();
                    dst.truncate(n.try_into().unwrap());
                    Err(CompileError {
                        pass: "use",
                        id: "contract-use-unresolved".into(),
                        message: String::from_utf8(dst).unwrap(),
                        span: u.span,
                        file: None,
                        related: Box::new([]),
                    })
                }
            },
            18 => check_text_profile(file.as_ref().unwrap()),
            19 => compile_file_output(
                file.as_ref().unwrap(),
                None,
                None,
                false,
                contract_lower::Profile::Web,
            )
            .map(|(p, _)| plan = Some(p))
            .map_err(first),
            50 => (|| -> Result<(), CompileError> {
                let checked =
                    contract_types::check(file.as_ref().unwrap(), contract_lower::tags::style)?;
                let analysis = contract_analyze::check(&checked)?;
                plan = Some(contract_lower::lower_at_tier(
                    &checked,
                    &analysis,
                    None,
                    tier.unwrap(),
                )?);
                Ok(())
            })(),
            51 => compile_file_inline(
                file.as_ref().unwrap(),
                None,
                None,
                CaptureSites::None,
                contract_lower::Profile::Web,
            )
            .map(|(p, _)| plan = Some(p))
            .map_err(first),
            52 => terminal::check(file.as_ref().unwrap()).map_err(first),
            53 => picker::check_manifest(file.as_ref().unwrap(), &Manifest::default())
                .and(orientationlock::check_manifest(
                    file.as_ref().unwrap(),
                    &Manifest::default(),
                ))
                .map_err(first),
            54 => compile_file_output(
                file.as_ref().unwrap(),
                None,
                None,
                false,
                contract_lower::Profile::Terminal,
            )
            .map(|(p, _)| plan = Some(p))
            .map_err(first),
            55 => vars(file.as_mut().unwrap()).map(|w| warnings.extend(w)),
            56 => compile_file_warned(
                file.as_ref().unwrap(),
                None,
                None,
                CaptureSites::None,
                contract_lower::Profile::Web,
                &mut warnings,
            )
            .map(|(p, _)| plan = Some(p))
            .map_err(first),
            0 => return (Ok(plan.unwrap()), warnings),
            1 => return (Err(error.unwrap()), warnings),
            _ => unreachable!(),
        };
        error = result.err();
        if entry.is_some() {
            log.extend([
                1,
                1,
                (log.len() / 5) as u32,
                stage,
                u32::from(error.is_some()),
            ]);
        } else {
            log.extend([stage, 0, NONE, u32::from(error.is_some())]);
        }
    }
}

pub(super) fn path(
    cx: &mut cx::CompileCx<'_>,
    path: &Path,
    supplied: Option<&str>,
    mode: u32,
    mapped: bool,
) -> Warned {
    let mut text = None;
    let mut notes = vec![];
    let mut plan = None;
    let mut failures = vec![];
    let mut completed = 0;
    let verify = mode == 7 && cx.is_verification_edit(path);
    loop {
        let mut reply = [NONE; 6];
        let stage = k::cli_driver_path(
            mode,
            supplied.is_some(),
            mapped,
            verify,
            plan.is_some(),
            matches!(plan, Some((_, Some(_)))),
            completed,
            failures.len().try_into().unwrap(),
            &mut reply,
        )
        .unwrap();
        let [_, flags, _, _, count, _] = reply;
        match stage {
            10 => match read_source_in(cx, path) {
                Ok(s) => text = Some(s),
                Err(e) => failures.push(e),
            },
            11 => {
                let input = supplied.or(text.as_deref()).unwrap();
                let capture = if flags & 8 != 0 {
                    CaptureSites::Verification
                } else {
                    (flags & 1 != 0).into()
                };
                let warnings = (flags & 4 != 0).then_some(&mut notes);
                let result = if flags & 16 != 0 {
                    compile_path_warned_inline(
                        path,
                        input,
                        capture,
                        flags & 2 != 0,
                        contract_lower::Profile::Web,
                        warnings,
                    )
                } else {
                    lowered::compile_path_warned_in(
                        cx,
                        path,
                        input,
                        capture,
                        flags & 2 != 0,
                        contract_lower::Profile::Web,
                        warnings,
                    )
                };
                match result {
                    Ok(pair) => plan = Some(pair),
                    Err(v) => failures = v,
                }
            }
            0 | 1 => {
                let sorted = if flags & 4 != 0 {
                    publish(notes)
                } else {
                    notes
                };
                failures.truncate(count as usize);
                let result = if stage == 0 {
                    Ok(plan.unwrap())
                } else {
                    Err(failures)
                };
                return (result, sorted);
            }
            _ => panic!("unexpected path request {stage}"),
        }
        completed = stage;
    }
}

// The producer keeps the foreign spans and related locations pinned until
// the ordered batch is copied. Rank computation and storage belong to K.
pub(super) fn publish(notes: Vec<CompileError>) -> Vec<CompileError> {
    let mut bytes = Vec::new();
    let mut ends = Vec::new();
    for e in &notes {
        for field in [&e.id, &e.message] {
            bytes.extend_from_slice(field.as_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
    }
    let mut order = vec![0; notes.len()];
    let n = k::cli_driver_warning_order(&bytes, &ends, &mut order).unwrap();
    assert_eq!(usize::try_from(n).unwrap(), notes.len());
    order
        .into_iter()
        .map(|i| notes[i as usize].clone())
        .collect()
}
