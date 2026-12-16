// The parser and lowering own the file, context, plan, map and diagnostic
// payloads. IDs are valid only for this synchronous invocation.
use super::*;
use vocab_turn::ffi::cli_v_compile_turn;

const NONE: u32 = u32::MAX;

fn fields(row: &CompileError, index: u32) -> [u32; 6] {
    let base = index.checked_mul(6).unwrap();
    let file = if row.file.is_some() { base + 4 } else { NONE };
    [base, base + 1, base + 2, base + 3, file, base + 5]
}

fn from_lease(ids: &[u32], lease: &[CompileError]) -> CompileError {
    let row = &lease[(ids[0] / 6) as usize];
    assert_eq!(ids, fields(row, ids[0] / 6), "mixed diagnostic leases");
    row.clone()
}

struct Lease<'a> {
    cx: Box<cx::CompileCx<'a>>,
    path: Option<&'a Path>,
    source: Option<&'a str>,
    read: Option<String>,
    file: Option<Box<File>>,
    plan: Option<Box<(Plan, Option<SourceMap>)>>,
}

// Execute exactly one requested external producer. The K turn chooses
// the next request, controls the warning loan and handles refusals.
impl Lease<'_> {
    fn produce(
        &mut self,
        request: &[u32],
        warnings: &mut Vec<CompileError>,
        syntax: &mut bool,
    ) -> Result<(u32, u32), Vec<CompileError>> {
        match request[0] {
            10 => {
                self.read = Some(read_source_in(&self.cx, self.path.unwrap())?);
                return Ok((1, NONE));
            }
            11 => {
                let src = match request[4] {
                    0 => self.source.unwrap(),
                    1 => self.read.as_deref().unwrap(),
                    _ => unreachable!(),
                };
                let result = lowered::vocabulary_lower(
                    &mut self.cx,
                    self.path.unwrap(),
                    src,
                    (request[1] != 0).into(),
                    request[2] != 0,
                    contract_lower::Profile::Web,
                    (request[3] != 0).then_some(warnings),
                    syntax,
                )?;
                let map = if result.1.is_some() { 0 } else { NONE };
                self.plan = Some(Box::new(result));
                return Ok((0, map));
            }
            12 => {
                self.file = Some(Box::new(
                    contract_syntax::parse(self.source.unwrap()).map_err(CompileError::from)?,
                ));
                return Ok((1, NONE));
            }
            13 => contract_syntax::resolve_clock_timelines(self.file.as_deref_mut().unwrap())
                .map_err(CompileError::from)?,
            14 => params(self.file.as_deref_mut().unwrap())?,
            15 => {
                vars(self.file.as_deref_mut().unwrap())?;
            }
            16 => sources::check_text_data_decls(self.file.as_deref().unwrap())?,
            17 => vocabulary_use(self.file.as_deref().unwrap())?,
            18 => check_text_profile(self.file.as_deref().unwrap())?,
            19 => {
                let (plan, _) = compile_file_output(
                    self.file.as_deref().unwrap(),
                    None,
                    None,
                    false,
                    contract_lower::Profile::Web,
                )?;
                self.plan = Some(Box::new((plan, None)));
                return Ok((0, NONE));
            }
            _ => unreachable!(),
        }
        Ok((NONE, NONE))
    }
}

pub(super) fn drive(
    path: Option<&Path>,
    source: Option<&str>,
    warned: bool,
    mapped: bool,
) -> Warned {
    let path_id = path.map_or(NONE, |_| 0);
    let source_id = source.map_or(NONE, |_| 0);
    let mut lease = Lease {
        cx: Box::new(cx::CompileCx::empty()),
        path,
        source,
        read: None,
        file: None,
        plan: None,
    };
    let mut history = Vec::new();
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut syntax = false;
    loop {
        let error_ids: Vec<_> = errors
            .iter()
            .enumerate()
            .flat_map(|(i, e)| fields(e, i as u32))
            .collect();
        let warning_ids: Vec<_> = warnings
            .iter()
            .enumerate()
            .flat_map(|(i, e)| {
                fields(e, i as u32)
                    .into_iter()
                    .chain([u32::from(warning_rank(e))])
            })
            .collect();
        let mut dst = vec![0; 9 + 6 * (errors.len() + warnings.len())];
        let n = cli_v_compile_turn(
            path_id,
            source_id,
            warned,
            mapped,
            &history,
            &error_ids,
            &warning_ids,
            syntax,
            &mut dst,
        )
        .unwrap();
        assert!(n >= 9, "K refused producer reply {n}");
        let stage = dst[0];
        if stage <= 1 {
            let split = 9 + 6 * dst[7] as usize;
            assert_eq!(n as usize, split + 6 * dst[8] as usize);
            let result = match stage {
                0 => {
                    assert_eq!(dst[5], 0);
                    let (plan, map) = *lease.plan.take().unwrap();
                    let published = match dst[6] {
                        NONE => None,
                        0 => Some(map.unwrap()),
                        _ => unreachable!(),
                    };
                    Ok((plan, published))
                }
                1 => Err(dst[9..split]
                    .chunks_exact(6)
                    .map(|ids| from_lease(ids, &errors))
                    .collect()),
                _ => unreachable!(),
            };
            let advice = dst[split..n as usize]
                .chunks_exact(6)
                .map(|ids| from_lease(ids, &warnings))
                .collect();
            return (result, advice);
        }
        let (value, map) = lease
            .produce(&dst, &mut warnings, &mut syntax)
            .unwrap_or_else(|rows| {
                errors = rows;
                (NONE, NONE)
            });
        history.extend_from_slice(&[stage, value, map]);
    }
}
