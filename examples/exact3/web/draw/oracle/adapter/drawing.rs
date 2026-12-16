use crate::{
    census::Census,
    draw_ffi as k,
    drawing_layout::{result, selected_text, text, wire, Layout},
    expr::Scope,
    plan::Plan,
};
use exact_plan::{Code, NodesRow};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};
// shared/adapter/file_map.rs: the publication-files crossing.
#[path = "draw_files.rs"]
mod files;

#[derive(Clone, Copy)]
pub(crate) enum Transport {
    Worker,
    PageTrial,
}

#[derive(Clone, Default)]
pub(crate) struct Drawings {
    names: Vec<u8>,
    carrier: Vec<u8>,
}

pub(crate) fn take<'a>(input: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(input[..4].try_into().unwrap()) as usize;
    let (a, b) = input[4..].split_at(n);
    *input = b;
    a
}

fn step(name: &str, detail: &str, step: u32, flags: u32, pages: u64) -> Result<(), String> {
    let message = result(|_, dst| {
        k::web_draw_request(name.as_bytes(), detail.as_bytes(), step, flags, pages, dst)
    })
    .0;
    if message.is_empty() {
        Ok(())
    } else {
        Err(text(message))
    }
}
// One job has one owner. Host effects return owned buffers synchronously,
// so nothing from one call can deliver a completion to a later publication.
fn file(
    slot: usize,
    name: &str,
    manifest: &[u8],
    app: &Path,
    resolve: &mut crate::ResolveInput<'_>,
) -> Result<(String, Vec<u8>, u64), String> {
    let (path, [mut flags, lo, hi]) =
        result(|info, dst| k::web_draw_manifest_row(manifest, name.as_bytes(), info, dst));
    let path = text(path);
    let pages = u64::from(lo) | (u64::from(hi) << 32);
    let mut job = [1, slot as u64, 0, 0];
    let mut request = [0; 6];
    let mut progress = [0; 5];
    let mut reply = [0; 7];
    let mut detail = String::new();
    let mut event = 0;
    let mut resolved = None;
    let mut content = None;
    loop {
        let diagnostic = result(|_, dst| {
            k::web_draw_file(
                name.as_bytes(),
                detail.as_bytes(),
                event,
                1,
                flags,
                pages,
                &reply,
                &mut job,
                &mut request,
                &mut progress,
                dst,
            )
        })
        .0;
        match progress[0] {
            0 => {
                let bytes: Vec<u8> = content.unwrap();
                assert_eq!(job[3], bytes.len() as u64);
                let path: std::path::PathBuf = resolved.unwrap();
                let mut relative = path.components();
                for _ in app.components() {
                    relative.next();
                }
                let key = crate::provenance::key(relative.as_path()).into_owned();
                return Ok((key, bytes, pages));
            }
            5 => return Err(text(diagnostic)),
            3 if progress[4] == 0 => {
                event = 0;
                continue;
            }
            3 => {}
            _ => panic!("invalid drawer file state"),
        }
        let [serial, epoch, op, handle, payload, cap] = request;
        assert_eq!(payload, slot as u64);
        reply = [serial, epoch, 0, handle, 1, 0, payload];
        let effect = match op {
            1 => resolve(&app.join(&path)).map(|path| {
                flags = k::web_draw_path(&wire::components(app), &wire::components(&path)).unwrap();
                resolved = Some(path);
            }),
            2 => std::fs::read(resolved.as_ref().unwrap()).and_then(|bytes| {
                if bytes.len() as u64 > cap {
                    return Err(std::io::Error::other("drawer exceeds byte capacity"));
                }
                reply[5] = bytes.len() as u64;
                content = Some(bytes);
                Ok(())
            }),
            _ => panic!("invalid drawer file operation"),
        };
        if let Err(error) = effect {
            detail = error.to_string();
            reply[2] = 5;
            reply[4] = 0;
        }
        event = 1;
    }
}

impl Drawings {
    pub(crate) fn read(
        manifest: Option<&Value>,
        plan: &exact_plan::Plan,
        map: &contract::SourceMap,
        app: &Path,
        inputs: &mut BTreeMap<String, Vec<u8>>,
        assets: &mut BTreeMap<String, Vec<u8>>,
        transport: Transport,
        resolve: &mut crate::ResolveInput<'_>,
    ) -> Result<Self, String> {
        let Some(manifest) = manifest else {
            return Ok(Self::default());
        };
        // serde_json writes the caller's Value; K reads it (json-value).
        let manifest = serde_json::to_vec(manifest).unwrap();
        let (keys, [object, ..]) = result(|info, dst| k::web_draw_manifest_names(&manifest, info, dst));
        step("", "", 0, object, 0)?;
        let mut rows = Vec::new();
        let mut keys = keys.as_slice();
        while !keys.is_empty() {
            rows.push(text(take(&mut keys).to_vec()));
        }
        let layouts = Layout::selected(plan, map, rows.iter().map(String::as_str))?;
        let mut data = Vec::new();
        for (slot, (name, layout)) in layouts.into_iter().enumerate() {
            let name = name.as_str();
            let (key, bytes, pages) = file(slot, name, &manifest, app, resolve)?;
            // This external dependency is tracked as residual Rust in coverage.csv.
            if bytes.starts_with(b"\0asm\x01\0\0\0") {
                wasmparser::Validator::new()
                    .validate_all(&bytes)
                    .map_err(|e| {
                        selected_text(
                            name.as_bytes(),
                            format!("cannot read drawer module: {e}").as_bytes(),
                            5,
                            0,
                        )
                    })?;
            }
            let (served, meta) = result(|info, dst| {
                k::web_draw_module(&bytes, &layout.raw, pages as u32, info, dst)
            });
            if meta[0] != 0 {
                return Err(selected_text(name.as_bytes(), &served, 5, 0));
            }
            let held = files::flat(inputs);
            let map = result(|_, dst| k::web_draw_publish_input(&held, key.as_bytes(), &bytes, dst)).0;
            *inputs = files::unflat(&map);
            wire::bytes(&mut data, name.as_bytes());
            wire::bytes(&mut data, &layout.raw);
            wire::bytes(&mut data, &served);
            data.push(meta[1] as u8);
        }
        let held = files::flat(assets);
        let published = result(|_, dst| k::web_drawing_publish(&data, transport as u8, &held, dst)).0;
        if published.is_empty() {
            return Ok(Self::default());
        }
        let mut input = published.as_slice();
        let carrier = take(&mut input).to_vec();
        let names = take(&mut input).to_vec();
        *assets = files::unflat(input);
        Ok(Self { names, carrier })
    }
    pub(crate) fn enabled(&self) -> bool {
        k::web_draw_enabled(&self.names).unwrap()
    }
    pub(crate) fn any_surface(plan: &Plan) -> bool {
        let f = &plan.facts;
        k::web_draw_any_surface(
            f.drawings.enabled(),
            f.worlds.enabled(),
            f.motion.enabled(),
            f.media.enabled(),
            f.modules.enabled(),
        )
        .unwrap()
    }
    pub(crate) fn can_share_data(plan: &Plan) -> bool {
        let f = &plan.facts;
        k::web_draw_can_share_data(
            f.drawings.enabled(),
            f.worlds.enabled(),
            f.motion.enabled(),
            f.media.enabled(),
            f.modules.can_share_data(),
        )
        .unwrap()
    }
    fn slot(&self, plan: &Plan, node: &NodesRow) -> i64 {
        let name = node
            .surface
            .map(|id| plan.str(plan.surfaces[id.0 as usize].name))
            .unwrap_or_default();
        k::web_draw_admits(
            &self.names,
            name.as_bytes(),
            node.node_type,
            node.surface.is_some(),
        )
        .unwrap()
    }
    pub(crate) fn admits(&self, plan: &Plan, node: &NodesRow) -> bool {
        self.slot(plan, node) >= 0
    }
    pub(crate) fn on_route(
        &self,
        plan: &Plan,
        runner: &exact_core_engine::DevStyleSnapshot,
    ) -> bool {
        if !self.enabled() {
            return false;
        }
        let mut route = Plan::new(plan);
        route.facts.route_arms = Some(crate::regions::selection(plan, runner));
        route.nodes.iter().any(|node| {
            let slot = self.slot(plan, &node);
            k::web_draw_on_route(
                slot,
                slot >= 0 && crate::regions::included(&route, node.parent, node.arm),
            )
            .unwrap()
        })
    }
}
pub(crate) fn codes<'a>(plan: &'a Plan<'_>, node: &NodesRow) -> impl Iterator<Item = Code> + 'a {
    let slot = plan.facts.drawings.slot(plan, node);
    let scale = plan.facts.worlds.scale(plan, node);
    let args = node.surface.map(|id| plan.surfaces[id.0 as usize].args);
    let count = args.map_or(0, |a| a.len);
    let mut ids = args.into_iter().flat_map(|a| a.iter());
    (0..).map_while(move |ordinal| {
        match k::web_draw_codes(slot, count, scale.is_some(), ordinal).unwrap() {
            -1 => None,
            -2 => scale,
            i => {
                assert_eq!(i, i64::from(ordinal));
                Some(plan.surface_args[ids.next().unwrap().0 as usize].expr)
            }
        }
    })
}
pub(crate) fn children(
    plan: &Plan,
    node: &NodesRow,
    site: usize,
    scope: &Scope,
    census: &mut Census,
    children: String,
) -> String {
    let index = plan.facts.drawings.slot(plan, node);
    if index < 0 {
        return crate::world::children(plan, node, site, scope, census, children);
    }
    let mut args = Vec::new();
    let label = text(result(|_, dst| k::web_draw_scope(site as u64, dst)).0);
    for code in codes(plan, node) {
        wire::bytes(
            &mut args,
            census.expression(plan, code, scope, &label).as_bytes(),
        );
    }
    text(
        result(|_, dst| {
            k::web_draw_children(site as u64, index as u32, &args, children.as_bytes(), dst)
        })
        .0,
    )
}
pub(crate) fn runtime(drawings: &Drawings) -> String {
    text(result(|_, dst| k::web_draw_runtime(&drawings.carrier, dst)).0)
}
pub(crate) fn turn(source: &str, runtime: Option<(&str, bool)>) -> Result<String, String> {
    let (script, viewport) = runtime.unwrap_or_default();
    let mode = runtime.is_some() as u8 + viewport as u8;
    let (v, info) =
        result(|meta, dst| k::web_draw_turn(source.as_bytes(), script.as_bytes(), mode, meta, dst));
    if info[0] == 0 {
        Ok(text(v))
    } else {
        Err(text(v))
    }
}
