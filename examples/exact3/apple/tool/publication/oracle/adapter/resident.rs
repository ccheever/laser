use super::publication_k::{ffi as k, walk};
use super::*;
use publication::Output;
pub use publication::Publication;
pub struct Resident;
impl Resident {
    pub fn app_sources(bytes: &[u8]) -> Result<Vec<String>> {
        crate::selection::app_sources(bytes)
    }
    pub fn check(session: &str, app: &Path) -> Result<()> {
        if !k::at_resident_check(session.as_bytes()).unwrap() {
            return Err("session id needs 1..40 ASCII letters, digits or hyphens".into());
        }
        fs::metadata(app.join("app.contract")).map_err(|e| e.to_string())?;
        walk::drive(app, None, true).map(drop).map_err(Into::into)
    }
    pub fn preflight(session: &str, app: &Path) -> Result<Option<PathBuf>> {
        let mut manifest: Option<contract::Manifest> = None;
        let mut compiled = None;
        let mut canvas = None;
        let mut admission = Admission::default();
        let mut names = Vec::new();
        let mut worker = None;
        let mut action = 0;
        let mut ok = true;
        loop {
            let id = manifest.as_ref().map_or("", |m| m.id.as_str());
            action = k::at_resident_preflight(
                action,
                ok,
                id.as_bytes(),
                names.len().try_into().unwrap(),
            )
            .unwrap();
            ok = true;
            match action {
                0 => return Ok(worker),
                1 => Self::check(session, app)?,
                2 => manifest = Some(contract::Manifest::read(app)?),
                3 => {
                    compiled = Some(origin::compile(
                        &app.join("app.contract"),
                        origin::Target::Resident,
                        |errors| contract::format_compile_errors(&errors).into(),
                    )?)
                }
                4 => {
                    haptics::Patterns::for_plan(
                        app,
                        &manifest.as_ref().unwrap().json,
                        &compiled.as_ref().unwrap().0,
                    )?;
                }
                5 => {
                    canvas = Some(crate::selection::resident_canvas(
                        &compiled.as_ref().unwrap().0,
                        app,
                        None,
                    )?)
                }
                6 => {
                    let (plan, map) = compiled.as_ref().unwrap();
                    inspect(plan, map, app, canvas.take().unwrap(), &mut admission);
                }
                7 => names = Self::app_sources(&compiled.as_ref().unwrap().0.encode())?,
                8 => crate::raise_open_file_limit(),
                9 => match exact_engine_carrier::built(app) {
                    Ok(w) => worker = Some(w),
                    Err(e) => {
                        ok = false;
                        let message = format!(
                            "open ios {id}: app sources {} need a data carrier. {e}",
                            names.join(", ")
                        );
                        admission.push(message.clone().into(), message);
                    }
                },
                10 => std::mem::take(&mut admission).finish()?,
                91 => {
                    return Err("open ios: invalid app.id; repair ASCII labels in app.json".into())
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn launch(session: &str, out: &Path, app: &Path) -> Result<Publication> {
        Self::launch_with(session, out, app, |_| Ok(()))
    }
    pub fn launch_with(
        session: &str,
        out: &Path,
        app: &Path,
        stage: impl FnMut(&str) -> Result<()>,
    ) -> Result<Publication> {
        let dir = out.join("source");
        let mut output = None;
        let mut exists = false;
        let mut action = 0;
        let mut failure = None;
        loop {
            action = k::at_resident_launch(action, failure.is_none(), exists).unwrap();
            match action {
                1 => failure = Self::check(session, app).err(),
                2 => match Output::claim(out) {
                    Ok(f) => output = Some(f),
                    Err(e) => failure = Some(e),
                },
                3 => exists = dir.exists(),
                4 => failure = fs::remove_dir_all(&dir).err().map(|e| e.to_string().into()),
                5 => failure = copy(app, &dir).err(),
                6 => {
                    return prebuilt::stamp_with(
                        session,
                        || Ok(output.unwrap()),
                        &dir.join("app.contract"),
                        app,
                        stage,
                        None,
                        None,
                    )
                }
                92 => {
                    drop(output.take());
                    return Err(failure.unwrap());
                }
                90 => return Err(failure.unwrap()),
                _ => unreachable!(),
            }
        }
    }
}
pub(super) fn copy(from: &Path, to: &Path) -> Result<()> {
    copy_dir(from, to, true)
}
pub(super) fn copy_dir(from: &Path, to: &Path, skip_exact: bool) -> Result<()> {
    walk::drive(from, Some((to, skip_exact)), false)
        .map(drop)
        .map_err(Into::into)
}
// ADMISSION_TYPES
fn inspect(
    plan: &exact_plan::Plan,
    map: &contract::SourceMap,
    source_app: &Path,
    mut canvas: crate::selection::CanvasSelection,
    admission: &mut Admission,
) -> (crate::selection::CanvasSelection, Vec<u8>) {
    let draws = !canvas.drawers.is_empty();
    let sharing = sharing::command_refusal(plan, draws, false);
    let gesture = swift_hooks::needs_gesture_bridge(plan);
    let styles = crate::selection::style_refusals_for_product(plan, false, draws);
    let single = canvas.single_refusal.take();
    let refusals = std::mem::take(&mut canvas.refusals);
    let nodes = plan.nodes.iter().map(|r| r.node_type).collect::<Vec<_>>();
    let conflicts = if draws {
        [
            exact_core_link::plan_uses_material(plan),
            exact_core_link::plan_uses_video(plan),
            exact_core_link::plan_uses_native_tab_bar(plan),
            exact_core_link::plan_uses_refresh(plan),
        ]
    } else {
        [false; 4]
    };
    let baked = exact_apple_stamp::vectors::bake(plan);
    let mut rows = vec![0; nodes.len() + styles.len() + refusals.len() + 7];
    let n = k::at_resident_admit(
        sharing.is_some(),
        gesture,
        styles.len().try_into().unwrap(),
        refusals.len().try_into().unwrap(),
        canvas.drawers.len().try_into().unwrap(),
        &nodes,
        exact_schema::NodeType::Svg as u8,
        &conflicts.map(u8::from),
        baked.is_err(),
        &mut rows,
    )
    .unwrap();
    let cmd = &["exact", "open", "ios", "/"];
    let located = |node, finding: &str| {
        let text = finding.replace('\n', " ");
        if let Some((file, (start, _))) = map.node(node) {
            let file = file.strip_prefix(source_app).unwrap_or(file);
            format!("{}:{}:{}: {text}", file.display(), start.line, start.col)
        } else {
            text
        }
    };
    for &row in &rows[..usize::try_from(n).unwrap()] {
        let i = row as u32 as usize;
        let tag = row >> 32;
        match tag {
            1 => {
                let message = sharing.as_ref().unwrap().1;
                admission.push(message.into(), message.into());
            }
            2 => {
                let text="Gesture programs, drag handles and reorder lists require a per-app iOS gesture bridge. Build a standalone app with `exact-apple-tool build simulator core --app <path/to/app.contract>`.";
                admission.push(Failure::finding(text, cmd), text.into());
            }
            3 => {
                let (node, name) = styles[i];
                let original=format!("UIKit cannot present {:?}; remove those styles or add their scene and applier translation",[(node,name)]);
                let message=format!("UIKit cannot present {name} on plan node {node}; remove the style or add its scene and applier translation");
                admission.push(original.into(), located(node as usize, &message));
            }
            4 => {
                let (node, msg) = &refusals[i];
                admission.push(
                    Failure::finding(single.as_deref().unwrap_or(msg), cmd),
                    located(*node, msg),
                );
            }
            5 => {
                let msg =
                    "this Canvas 2D catalogue has no Svg companion; separate those compositions";
                admission.push(msg.into(), located(i, &format!("{msg} (plan node {i})")));
            }
            6..=9 => {
                let msg=["plans combining Canvas and native glass/materials are not yet supported on Apple",
                "plans combining Canvas and <video> are not yet supported on Apple",
                "plans combining Canvas and native UITabBarController are not yet supported on Apple",
                "plans combining Canvas and pull-to-refresh are not yet supported on Apple"][(tag-6) as usize];
                admission.push(msg.into(), msg.into());
            }
            10 => {
                let error = baked.as_ref().unwrap_err().to_owned();
                let msg = format!("SVG bake refused: {error}");
                admission.push(error.into(), msg);
            }
            _ => unreachable!(),
        }
    }
    (canvas, baked.unwrap_or_default())
}
