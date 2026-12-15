extern crate active_bindings as k;
use crate::{census::Census, plan::Plan};
use exact_plan::{ActionsId, Code, Opcode, ResourcesId};

#[derive(Clone, Default)]
pub(crate) struct Replies {
    pub live: bool,
    pub sites: Sites,
    codes: Vec<u32>,
    streams: Vec<u32>,
}
#[derive(Clone, Default)]
pub struct Sites(Vec<u32>);
impl Sites {
    pub fn contains(&self, id: &usize) -> bool {
        k::web_active_site(&self.0, size(*id)).unwrap()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
fn size(n: usize) -> u32 {
    n.try_into().unwrap()
}
fn result(code: i64, name: &str) -> Result<u32, String> {
    if code < 0 {
        Err(k::text(|d| {
            k::web_active_replies_error(code, name.as_bytes(), d)
        }))
    } else {
        Ok(code.try_into().unwrap())
    }
}
fn pack<'a>(values: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let (mut data, mut ends) = (vec![], vec![]);
    for s in values {
        data.extend_from_slice(s.as_bytes());
        ends.push(size(data.len()));
    }
    (data, ends)
}
impl Replies {
    pub fn patch(&self, dom: String) -> Result<String, String> {
        k::render(|d| k::web_active_replies_patch(size(self.sites.0.len()), dom.as_bytes(), d))
            .map_err(|e| k::hook_error(e, "if(row.text!==undefined){"))
    }
    pub fn transport(&self, template: String, launch: bool) -> Result<String, String> {
        k::render(|d| {
            k::web_active_replies_transport(
                size(self.streams.len() / 5),
                launch as u32,
                template.as_bytes(),
                d,
            )
        })
        .map_err(|e| {
            if e == -4 {
                k::hook_error(e, "/*request.send*/")
            } else {
                result(e, "").unwrap_err()
            }
        })
    }
    pub fn select_reader(&mut self, site: usize, text: Code) {
        let sites = &mut self.sites.0;
        let (ns, nc) = (sites.len(), self.codes.len());
        sites.push(0);
        self.codes.extend([0, 0]);
        let flags = k::web_active_select_reader(
            size(site),
            text.offset,
            text.len,
            size(ns),
            size(nc / 2),
            sites,
            &mut self.codes,
        )
        .unwrap();
        assert!(flags >= 0);
        sites.truncate(ns + (flags as usize & 1));
        self.codes.truncate(nc + (flags as usize & 2));
    }
    pub fn reads_live_markdown(&self, codes: &[Code]) -> bool {
        let rows: Vec<_> = codes.iter().flat_map(|c| [c.offset, c.len]).collect();
        k::web_active_reads_live_markdown(&self.codes, &rows).unwrap()
    }
    pub fn enabled(&self) -> bool {
        k::web_active_replies_enabled(size(self.sites.0.len()), size(self.streams.len() / 5))
            .unwrap()
    }
    pub fn actions(&self) -> impl Iterator<Item = ActionsId> + '_ {
        let mut rows = vec![0; self.streams.len()];
        let n = k::web_active_replies_actions(&self.streams, &mut rows).unwrap();
        rows.truncate(n.try_into().unwrap());
        rows.into_iter().map(ActionsId)
    }
    pub fn read(
        manifest: &serde_json::Value,
        plan: &Plan,
        map: &contract::SourceMap,
    ) -> Result<Self, String> {
        let tag = match manifest.get("web_live_markdown") {
            None => 0,
            Some(serde_json::Value::Bool(false)) => 1,
            Some(serde_json::Value::Bool(true)) => 2,
            _ => 3,
        };
        let live = result(k::web_active_replies_read(tag, 0, 0).unwrap(), "")? != 0;
        let list = map.event_streams()?;
        result(
            k::web_active_replies_read(
                tag,
                size(list.len()),
                crate::resource::sources::keyed(plan) as u32,
            )
            .unwrap(),
            "",
        )?;
        let mut streams = vec![];
        let (rdata, rends) = pack(plan.resources.iter().map(|r| plan.str(r.name)));
        let (adata, aends) = pack(plan.actions.iter().map(|r| plan.str(r.name)));
        for (name, spec) in list {
            let id = result(
                k::web_active_replies_match(name.as_bytes(), &rdata, &rends, 0).unwrap(),
                name,
            )?;
            let row = &plan.resources[id as usize];
            let f = plan.fetch_named(plan.str(row.source));
            let (headers, ends) = pack(
                f.into_iter()
                    .flat_map(|f| plan.fetch_parts(f.headers).map(|(n, _)| n)),
            );
            let idle = result(
                k::web_active_replies_fetch(
                    plan.pagination(ResourcesId(id)).is_some() as u32,
                    f.is_some() as u32,
                    row.keep as u32,
                    row.args.len,
                    f.map_or(0, |f| size(plan.str(f.body).len())),
                    f.map_or(0, |f| f.params.len),
                    f.map_or(0, |f| size(plan.str(f.pointer).len())),
                    f.map_or("", |f| plan.str(f.method)).as_bytes(),
                    &headers,
                    &ends,
                    spec.idle_ms.is_some() as u32,
                    spec.idle_ms.unwrap_or_default(),
                )
                .unwrap(),
                name,
            )?;
            let callback = |name: &str| -> Result<u32, String> {
                let id = result(
                    k::web_active_replies_match(name.as_bytes(), &adata, &aends, 1).unwrap(),
                    name,
                )?;
                let action = &plan.actions[id as usize];
                let refresh = crate::active::access(plan, action.body, Opcode::Refresh);
                Ok(result(
                    k::web_active_replies_callback(id, action.params.len, size(refresh.len()))
                        .unwrap(),
                    name,
                )? + 1)
            };
            let n = streams.len() / 5;
            streams.extend([0; 5]);
            let used = k::web_active_replies_insert(
                size(n),
                row.name.0,
                idle,
                callback(&spec.on_event)?,
                spec.on_open
                    .as_deref()
                    .map(callback)
                    .transpose()?
                    .unwrap_or(0),
                spec.on_end
                    .as_deref()
                    .map(callback)
                    .transpose()?
                    .unwrap_or(0),
                &mut streams,
            )
            .unwrap();
            streams.truncate(5 * usize::try_from(used).unwrap());
        }
        Ok(Self {
            live,
            streams,
            ..Self::default()
        })
    }
}

pub fn content(plan: &Plan, site: usize, text: String) -> String {
    k::text(|d| {
        k::web_active_replies_content(&plan.facts.replies.sites.0, size(site), text.as_bytes(), d)
    })
}
pub fn emit(plan: &Plan, census: &mut Census, js: &mut String) {
    let replies = &plan.facts.replies;
    let module = include_bytes!(concat!(env!("OUT_DIR"), "/reader.wasm"));
    let names: Vec<_> = plan.resources.iter().map(|r| r.name.0).collect();
    let mut ends = vec![];
    let mut bodies = String::new();
    let mut jobs = vec![0; names.len() * 6];
    let count = k::web_active_stream_jobs(&replies.streams, &names, &mut jobs).unwrap();
    for job in jobs[..usize::try_from(count).unwrap()].chunks_exact(2) {
        if let Some(action) = job[1].checked_sub(1) {
            let mut scope = crate::expr::Scope::default();
            scope.turns = true;
            let label = k::text(|d| k::web_active_stream_label(job[0], d));
            bodies.push_str(&census.action_expression(plan, ActionsId(action), &scope, &label));
        }
        ends.push(size(bodies.len()));
    }
    js.push_str(&k::text(|d| {
        k::web_live_replies_emit(
            &replies.streams,
            &names,
            &ends,
            bodies.as_bytes(),
            size(replies.sites.0.len()),
            module,
            d,
        )
    }));
}
