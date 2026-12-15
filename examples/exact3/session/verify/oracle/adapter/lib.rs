#![forbid(unsafe_code)]
mod authored;
mod call_failures;
mod call_ordering;
#[doc(hidden)]
pub mod canonical;
mod child;
mod facts;
mod failure_replay;
mod failure_view;
mod key;
mod properties;
mod replay;
mod requests;
mod results;
pub mod scene_checks;
mod seed;
mod served;
pub mod symmetry;
#[cfg(test)]
mod termination_tests;
mod urls;
mod walk;
mod world;

pub use exact_session_verify_api as api;
pub use served::{receipt, served, SEED};
pub use world::{Answers, Process};

use api::{Claim, Counterexample, Evidence, Merge, Outcome, Receipt};
use exact_core_engine::{Compiled, CoreEngine};
use exact_session::Carrying;
use facts::Route;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use world::World;

/// The walk's bound and how it counts states.
#[derive(Clone, Debug)]
pub struct Options {
    /// Inputs after an open, at most.
    pub depth: u32,
    /// States visited, at most.
    pub budget: u64,
    pub merge: Merge,
    /// The engine each fork builds.
    pub built: Built,
    /// When true, Stage 2 VM lowering validation fails closed (`Outcome::Unknown`) on any body
    /// outside the validated fragment (`LLP 1196` D5a). Real mismatches always fail closed.
    pub strict_lowering: bool,
    /// Qualified E12 protocol doubles for native module packages (`package_id -> (version, binding)`).
    pub modeled_protocols: BTreeMap<String, (String, exact_module_door::Binding)>,
    /// A seeded failure, for the checks that must refuse it; none outside them.
    #[doc(hidden)]
    pub seed: Option<Seed>,
}

/// The engine the walk forks.
#[derive(Clone, Copy, Debug)]
pub enum Built {
    /// The session's: compiled once, with its source map and the development router.
    Development,
    /// From the delivered plan by `build`, the constructor a host uses with the links its
    /// registry selects, so that a walk sees what that host does.
    Host(fn(&[u8], u64) -> Result<CoreEngine, String>),
}
/// Each seeded failure the checks refuse (LLP 1177.010 W1).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    /// A walk cut by its budget reports no cut.
    CutClaimsWhole,
    /// A counterexample drops its last input, so it does not replay.
    Misplaced,
    /// The receipt is built without one fact's claim.
    OmitsFact,
    /// The not-found route is opened at a URL of one segment, which a pattern can match.
    ShortUnmatched,
    /// The engine panics where the location table refuses a pushed URL, in the walk and in
    /// the session that replays it.
    RestoresPanic,
    /// Uses the live URL projection as its own cold control.
    UrlUsesLive,
    /// Reports a hidden failure as presented.
    RequestSkipsPresentation,
    /// Skips calls cancelled by a reply after their release.
    CallSkipsLaterCancelled,
    /// Lets the first missing failure hide a replayable one.
    RequestStopsAtFirstFailure,
    /// Writes a different failure word into the test.
    RequestWrongFailureWord,
    /// A duplicate uses another release's live capability.
    ResultRedirectsDuplicate,
    /// Skips render binding bodies in the termination analysis.
    TerminationOmitsRender,
    /// Compiles the auxiliary entry without its warning locations.
    TerminationUnmappedEntry,
    /// Drops one compiler warning from the termination obligation.
    TerminationDropsWarning,
    /// Drops the refusal of an unread scene before reporting claims.
    SceneSkipsUnread,
    /// Skips the engine's next due timer.
    TimerSkipsDeadline,
    /// Includes raw monotonic `Kernel.epoch` in canonical state (blocks cycle merging).
    ExactRawEpoch,
    /// Omits stamp validity relations (`Admission.stamp`, `Receipts.stamp`).
    ExactOmitStampRelation,
    /// Omits the first root slot from canonical state (caught by falsification backstop).
    ExactLossySlot,
    /// Omits cached resource values from canonical state.
    ExactOmitCachedResources,
    /// Pins the 256-bit canonical digest to `[0u8; 32]` to verify exact byte equality.
    ExactForceHashCollision,
    /// Marks an opaque surface in canonical state (downgrades `Exhaustive` to `Tested`).
    ExactForceOpaque,
    /// Adds a quadratic slot rescan (caught by 8x linear work law).
    ExactQuadraticRescan,
    /// Forces merge-falsification replay checks on every merge.
    ExactForceFalsificationSample,
    #[cfg(test)]
    TimerExtraInput,
    #[cfg(test)]
    ResultExtraArrival,
    #[cfg(test)]
    ResultRedirectsRetiredCall,
    #[cfg(test)]
    RequestExtraFailure,
    #[cfg(test)]
    RequestExtraWitness,
    #[cfg(test)]
    CallExtraFailure,
    #[cfg(test)]
    UrlExtraOpen,
}

/// Why no receipt was made.
#[derive(Debug)]
pub enum Refusal {
    /// The app's source does not compile.
    NoApp(String),
    /// The walk or the receipt failed.
    Failed(String),
}
include!("verify_limits.rs");
impl Default for Options {
    fn default() -> Self {
        Self {
            depth: select(0, 0) as u32,
            budget: select(0, 1),
            merge: Merge::Key,
            built: Built::Development,
            strict_lowering: false,
            modeled_protocols: BTreeMap::new(),
            seed: None,
        }
    }
}

// Verifier decisions
fn mode(op: u32, a: bool, b: bool, c: bool, n: u64) -> u64 {
    vfy::vfy_verify(op, a, b, c, n, &[], &[]).unwrap()
}
fn select(op: u32, n: u64) -> u64 {
    mode(op, false, false, false, n)
}
fn flags(op: u32, a: bool, b: bool, c: bool) -> u64 {
    mode(op, a, b, c, 0)
}
fn has(a: bool) -> bool {
    flags(16, a, false, false) == 1
}
fn compare(op: u32, x: &str, y: &str) -> bool {
    vfy::vfy_verify(op, false, false, false, 0, x.as_bytes(), y.as_bytes()).unwrap() == 1
}
fn show(op: u32, x: &str, y: &str, z: &str, u: &str, n: u64, m: u64) -> String {
    let mut dst = vec![0; 350 + x.len() + y.len() + z.len() + u.len()];
    let size = vfy::vfy_verify_text(
        op,
        &[],
        x.as_bytes(),
        y.as_bytes(),
        z.as_bytes(),
        u.as_bytes(),
        n,
        m,
        &mut dst,
    )
    .unwrap();
    assert!(size > 0 && size <= dst.len() as u64);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
fn message(op: u32) -> String {
    show(op, "", "", "", "", 0, 0)
}
fn one(op: u32, x: &str) -> String {
    show(op, x, "", "", "", 0, 0)
}
fn join(op: u32, items: impl Iterator<Item = String>) -> String {
    items
        .reduce(|x, y| show(op, &x, &y, "", "", 0, 0))
        .unwrap_or_default()
}
fn number(op: u32, n: u64) -> String {
    show(op, "", "", "", "", n, 0)
}
fn width(s: &str, n: u64) -> u64 {
    vfy::vfy_pattern(0, s.as_bytes(), n, false, &mut []).unwrap()
}
fn pattern(s: &str, n: u64, missing: bool, short: bool) -> String {
    let mut dst = vec![0; 32 + s.len() + 2 * n as usize];
    let op = match flags(3, missing, false, false) {
        4 => 2,
        5 => 1,
        _ => unreachable!(),
    };
    let size = vfy::vfy_pattern(op, s.as_bytes(), n, short, &mut dst).unwrap();
    assert!(size <= dst.len() as u64);
    dst.truncate(size as usize);
    String::from_utf8(dst).unwrap()
}
pub fn verify(
    app: &Path,
    options: &Options,
    carrying: Carrying,
    answers: Option<Box<dyn Answers>>,
) -> Result<Receipt, Refusal> {
    let mut collection = false;
    let compiled = Compiled::verification_with_refusal(&app.join(message(1)), |e| {
        collection = compare(1, &e.id, "");
        e.to_string()
    })
    .map_err(|s| Refusal::NoApp(if has(collection) { one(2, &s) } else { s }))?;
    let tests = authored::read(app).map_err(Refusal::NoApp)?;
    walked(app, &compiled, options, carrying, answers, tests).map_err(Refusal::Failed)
}
fn walked(
    app: &Path,
    compiled: &Compiled,
    options: &Options,
    carrying: Carrying,
    answers: Option<Box<dyn Answers>>,
    tests: Vec<contract_syntax::TestDecl>,
) -> Result<Receipt, String> {
    let plan = compiled.plan();
    let seed = options.seed;
    let termination = match flags(
        2,
        seed == Some(Seed::TerminationOmitsRender),
        seed == Some(Seed::TerminationUnmappedEntry),
        false,
    ) {
        1 => contract::check_app_termination_omitting_bindings(plan, app),
        2 => contract::check_app_termination_without_entry_maps(plan, app),
        3 => contract::check_app_termination(plan, app),
        _ => unreachable!(),
    };
    let router = plan
        .router
        .map(|id| plan.str(plan.slot(id).name))
        .unwrap_or_default();
    let longest = plan
        .routes
        .iter()
        .fold(0, |n, r| width(plan.str(r.pattern), n));
    let mut routes = vec![];
    let mut roots = vec![message(3)];
    for r in &plan.routes {
        let url = pattern(
            plan.str(r.pattern),
            longest,
            r.notfound,
            seed == Some(Seed::ShortUnmatched),
        );
        if !roots.iter().any(|s| compare(4, s, &url)) {
            roots.push(url.clone())
        }
        routes.push(Route {
            name: plan.str(r.name).into(),
            number: select(15, routes.len() as u64) as u32,
            url,
        });
    }
    let projection = urls::Projection::new(plan)?;
    let calls = exact_core_plan::has_app_sources(plan);
    let host = matches!(options.built, Built::Host(_));
    let provider = flags(5, calls, host, answers.is_some());
    if provider == 7 {
        return Err(message(4));
    }
    let journal = child::Journal::from_env()?;
    let mut world = World::new(match provider {
        6 => None,
        8 => answers,
        9 => Some(Box::new(Process::start(carrying(app)?())?)),
        _ => unreachable!(),
    });
    let program = verification_program(app);
    let mut context = walk::Context::new(router, &journal, &projection, plan);
    if let Some((file, _)) = &program {
        let collection = plan
            .sources
            .iter()
            .any(|s| compare(6, plan.str(s.name), ""));
        let report = symmetry::analyze_file(file, !calls, collection);
        context = context.with_symmetry(walk::SymmetryContext {
            report,
            id_slots: collect_id_slots(file),
        });
    }
    let walk = match (
        flags(7, host, calls, seed == Some(Seed::RestoresPanic)),
        options.built,
    ) {
        (10, Built::Host(build)) => {
            let bytes = plan.encode();
            walk::walk(
                &|| build(&bytes, SESSION),
                &mut world,
                &roots,
                &context,
                options,
            )?
        }
        (11, _) => walk::walk(
            &|| CoreEngine::compiled(compiled, SESSION).map(seed::Panics),
            &mut world,
            &roots,
            &context,
            options,
        )?,
        (12, _) => walk::walk(
            &|| CoreEngine::compiled(compiled, SESSION),
            &mut world,
            &roots,
            &context,
            options,
        )?,
        _ => unreachable!(),
    };
    let replay = |path: &[walk::Input], panics| {
        replay::replay(
            app,
            carrying.clone(),
            (path, panics),
            (router, &journal),
            seed,
            |_| Ok(()),
        )
    };
    let mut outcomes = vec![];
    let mut claims = vec![];
    let mut termination = Some(termination);
    for i in 0.. {
        match select(8, i) {
            0 => break,
            1 => outcomes.push(
                walk.urls
                    .claim(&walk.walked, &replay, app, carrying.clone(), plan),
            ),
            2 => outcomes.push(walk.requests.claim(
                &walk,
                &replay,
                app,
                carrying.clone(),
                &context,
                calls,
            )),
            3 => outcomes.push(walk.results.claim(
                &walk.walked,
                app,
                carrying.clone(),
                &context,
                calls,
            )),
            4 => {
                claims = facts::claims(
                    &walk,
                    &routes,
                    &replay,
                    options,
                    std::mem::take(&mut outcomes).try_into().unwrap(),
                )
            }
            5 => claims.push(facts::termination(termination.take().unwrap(), app, seed)),
            _ => unreachable!(),
        }
    }
    let mut props: Vec<_> = tests
        .iter()
        .map(|t| authored::check(t, app, compiled, options, calls, &journal))
        .collect();
    let side = properties::read_sidecar(app)?;
    let mut world = vec![];
    for i in 0.. {
        match mode(9, host, plan.timers.is_empty(), calls, i) {
            0 => break,
            40 => world.push(scene_checks::HOSTLESS_SCENE_SCOPE.to_string()),
            k => world.push(message(k as u32)),
        }
    }
    world.extend(walk.orbit_scope.clone());
    let unknown = |kind, why, detail| {
        Claim::authored(
            message(kind),
            Outcome::Unknown { obligation: why },
            message(detail),
        )
    };
    if let Some((file, expanded)) = &program {
        props.extend(properties::check_all(file, expanded, &side, &walk, &replay));
        let lowering = contract_validate::validate_plan(file, expanded, plan);
        let differences = lowering.mismatches();
        let validated = lowering.require_all_validated();
        match flags(
            10,
            !differences.is_empty(),
            validated.is_ok(),
            options.strict_lowering,
        ) {
            13 => props.push(unknown(
                13,
                join(14, differences.iter().map(ToString::to_string)),
                15,
            )),
            14 => world.push(message(16)),
            15 => props.push(unknown(
                13,
                join(14, validated.unwrap_err().iter().map(ToString::to_string)),
                17,
            )),
            16 => world.push(number(18, validated.unwrap_err().len() as u64)),
            _ => unreachable!(),
        }
        let scroll = scene_checks::check_quiet_scroll_advisory(file, expanded);
        if has(!scroll.is_empty()) {
            let quiet = scroll
                .iter()
                .fold(0, |n, s| mode(11, s.has_scroll_reader, false, false, n));
            world.push(show(19, "", "", "", "", quiet, scroll.len() as u64))
        }
    }
    let mut packages: BTreeSet<_> = plan
        .modules
        .iter()
        .map(|m| plan.str(m.package).to_owned())
        .collect();
    if let Some((file, _)) = &program {
        packages.extend(file.modules.iter().map(|m| m.package.clone()));
    }
    if flags(
        12,
        packages.is_empty(),
        options.modeled_protocols.is_empty(),
        false,
    ) != 17
    {
        packages.extend(options.modeled_protocols.keys().cloned());
        let coverage =
            exact_module_doubles::ProtocolCoverage::evaluate(&packages, &options.modeled_protocols);
        world.extend(coverage.receipt_lines());
        if flags(12, false, false, coverage.coverage_complete) == 19 {
            props.push(unknown(
                20,
                one(
                    21,
                    &join(
                        23,
                        coverage.unmodeled_packages.iter().map(ToString::to_string),
                    ),
                ),
                22,
            ))
        }
    }
    for state in &walk.states {
        let Some(occ) = state.occluded.first() else {
            continue;
        };
        let bound = |v: f32| number(31, v.to_bits().into());
        let (x, y, w, h) = occ.bounds;
        let bounds = show(27, &bound(x), &bound(y), &bound(w), &bound(h), 0, 0);
        let hits = join(
            23,
            occ.hits_observed.iter().map(|hit| {
                match (flags(17, hit.is_some(), false, false), hit) {
                    (22, Some(id)) => number(28, (*id).into()),
                    (24, None) => message(29),
                    _ => unreachable!(),
                }
            }),
        );
        let detail = show(
            24,
            &state.observed.url,
            &bounds,
            &one(30, &hits),
            "",
            occ.node.into(),
            0,
        );
        let example = Counterexample {
            inputs: state.path.iter().map(walk::Input::to_string).collect(),
        };
        let result = replay(&state.path, false)
            .and_then(|r| example.replayed(state.observed.key, r.key, r.checkpoint, r.inputs));
        props.push(match (flags(13, result.is_ok(), false, false), result) {
            (20, Ok(counterexample)) => Claim::authored(
                message(25),
                Outcome::False {
                    evidence: Evidence::of(walk.walked.clone()),
                    counterexample,
                },
                detail,
            )
            .assuming(&[scene_checks::HOSTLESS_SCENE_SCOPE.into()]),
            (21, Err(why)) => Claim::authored(
                message(25),
                Outcome::Unknown {
                    obligation: one(26, &why),
                },
                detail,
            ),
            _ => unreachable!(),
        });
        break;
    }
    let path = app.canonicalize().map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    Receipt::with_properties(name, world, claims, props)
}
fn verification_program(app: &Path) -> Option<(contract_syntax::File, contract_syntax::Expanded)> {
    let program = contract::load_program_for_verification(&app.join(message(1))).ok()?;
    debug_assert!(program.1.instances.iter().all(|i| has(i.span.is_none())));
    Some(program)
}
fn collect_id_slots(file: &contract_syntax::File) -> BTreeMap<String, String> {
    let mut ids = BTreeMap::new();
    for state in file.components.iter().flat_map(|c| &c.states) {
        if let contract_syntax::Expr::Typed(_, ty, _) = &state.expr {
            if let Some(id) = extract_id_entity(ty) {
                ids.insert(state.name.clone(), id);
            }
        }
    }
    ids
}
fn extract_id_entity(mut ty: &contract_syntax::TypeExpr) -> Option<String> {
    use contract_syntax::TypeExpr;
    loop {
        match (
            flags(
                14,
                matches!(ty, TypeExpr::Id(..)),
                matches!(ty, TypeExpr::Option(..)),
                false,
            ),
            ty,
        ) {
            (1, TypeExpr::Id(entity, _, _)) => return Some(entity.clone()),
            (2, TypeExpr::Option(inner, _)) => ty = inner,
            (0, _) => return None,
            _ => unreachable!(),
        }
    }
}
