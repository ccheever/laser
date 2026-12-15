extern crate active_bindings as k;
use crate::{census::Census, plan::Plan};
use exact_plan::{ActionsId, Code, Opcode, ResourcesId};

#[derive(Clone, Default)]
pub(crate) struct Replies {
    pub live: bool,
    pub sites: Sites,
}

type Session = k::replies::host::Session;
pub struct Sites(std::cell::RefCell<Session>);

impl Default for Sites {
    fn default() -> Self {
        let mut owner = Session::new(1).unwrap();
        owner.create(0).unwrap();
        Self(owner.into())
    }
}
impl Clone for Sites {
    fn clone(&self) -> Self {
        let mut nodes = vec![0; self.count(0) as usize];
        let mut inputs = vec![0; self.count(1) as usize];
        let rows = self.streams();
        assert!(self
            .0
            .borrow_mut()
            .save(0, &mut nodes, &mut inputs)
            .unwrap());
        let mut other = Self::default();
        assert!(other
            .0
            .get_mut()
            .restore(0, &nodes, &inputs, &rows)
            .unwrap());
        other
    }
}
impl Sites {
    fn count(&self, table: u32) -> u32 {
        self.0.borrow_mut().count(0, table).unwrap()
    }
    fn streams(&self) -> Vec<u32> {
        let mut dst = vec![0; 5 * self.count(2) as usize];
        assert!(self.0.borrow_mut().rows(0, &mut dst).unwrap());
        dst
    }
    pub fn contains(&self, id: &usize) -> bool {
        self.0.borrow_mut().contains(0, *id as u64).unwrap()
    }
    pub fn is_empty(&self) -> bool {
        self.count(0) == 0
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
        k::render(|d| k::web_active_replies_patch(self.sites.count(0), dom.as_bytes(), d))
            .map_err(|e| k::hook_error(e, "if(row.text!==undefined){"))
    }
    pub fn transport(&self, template: String, launch: bool) -> Result<String, String> {
        k::render(|d| {
            k::web_active_replies_transport(
                self.sites.count(2),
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
        assert!(self
            .sites
            .0
            .get_mut()
            .select(0, site as u64, text.offset, text.len)
            .unwrap());
    }
    pub fn reads_live_markdown(&self, codes: &[Code]) -> bool {
        let rows: Vec<_> = codes.iter().flat_map(|c| [c.offset, c.len]).collect();
        self.sites.0.borrow_mut().reads(0, &rows).unwrap()
    }
    pub fn enabled(&self) -> bool {
        k::web_active_replies_enabled(self.sites.count(0), self.sites.count(2)).unwrap()
    }
    pub fn actions(&self) -> impl Iterator<Item = ActionsId> + '_ {
        let streams = self.sites.streams();
        let mut rows = vec![0; streams.len()];
        let n = k::web_active_replies_actions(&streams, &mut rows).unwrap();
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
        let mut sites = Sites::default();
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
            let names = [
                Some(spec.on_event.as_str()),
                spec.on_open.as_deref(),
                spec.on_end.as_deref(),
            ];
            let (data, ends) = pack(names.iter().map(|name| name.unwrap_or_default()));
            let flags = names.map(|n| n.is_some() as u32);
            let mut ids = [0i64; 3];
            assert!(
                k::web_active_reply_candidates(&data, &ends, &flags, &adata, &aends, &mut ids)
                    .unwrap()
            );
            let (mut params, mut refresh) = ([0; 3], [0; 3]);
            for (i, &action) in ids.iter().enumerate() {
                if let Ok(index) = usize::try_from(action) {
                    let row = &plan.actions[index];
                    params[i] = row.params.len;
                    refresh[i] = size(crate::active::access(plan, row.body, Opcode::Refresh).len());
                }
            }
            let mut blame = [0u32];
            let code = sites
                .0
                .get_mut()
                .commit(0, row.name.0, idle, &ids, &params, &refresh, &mut blame)
                .unwrap();
            result(code, names[blame[0] as usize].unwrap_or_default())?;
        }
        Ok(Self { live, sites })
    }
}

pub fn content(plan: &Plan, site: usize, text: String) -> String {
    k::text(|d| {
        k::web_active_reply_text(plan.facts.replies.sites.contains(&site), text.as_bytes(), d)
    })
}
pub fn emit(plan: &Plan, census: &mut Census, js: &mut String) {
    let replies = &plan.facts.replies;
    let streams = replies.sites.streams();
    let module = include_bytes!(concat!(env!("OUT_DIR"), "/reader.wasm"));
    let names: Vec<_> = plan.resources.iter().map(|r| r.name.0).collect();
    let mut ends = vec![];
    let mut bodies = String::new();
    let mut jobs = vec![0; names.len() * 6];
    let count = k::web_active_stream_jobs(&streams, &names, &mut jobs).unwrap();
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
            &streams,
            &names,
            &ends,
            bodies.as_bytes(),
            replies.sites.count(0),
            module,
            d,
        )
    }));
}
