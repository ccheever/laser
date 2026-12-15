use crate::{
    expr::{lower, Scope},
    image_k as k,
    plan::Plan,
    projection::props,
};
use exact_plan::NodesRow;

#[derive(Clone, Default)]
pub(crate) struct Media {
    pub(crate) enabled: bool,
}
impl Media {
    pub(crate) fn detect(plan: &exact_plan::Plan) -> Self {
        let tags = plan.nodes.iter().map(|n| n.node_type).collect::<Vec<_>>();
        let enabled = k::web_media_read(&tags).unwrap() != 0;
        crate::image_call("media");
        Self { enabled }
    }
    pub(crate) fn init(plan: &mut Plan, census: &mut crate::census::Census) {
        let media = Self::detect(plan);
        if media.enabled {
            plan.facts.media = media.clone();
            census.media = media;
        }
    }
    pub(crate) fn enabled(&self) -> bool {
        self.enabled
    }
}
fn text(mut bytes: Vec<u8>, n: i64) -> String {
    bytes.truncate(n.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}
pub(crate) fn row_field(plan: &Plan, node: &NodesRow, scope: &Scope) -> Result<String, String> {
    let enabled = plan.facts.media.enabled();
    let tag = node.node_type as u32;
    let mut rows = vec![];
    for bid in node.bindings.iter() {
        let b = plan.binding(bid);
        rows.extend([b.kind as u32, b.id as u32, 0]);
    }
    let mut start = 0;
    let mut entries = vec![];
    let mut values = vec![];
    loop {
        let next = k::web_media_next(enabled, tag, &rows, start).unwrap();
        if next == 0 {
            break;
        }
        start = next;
        let b = plan.binding(node.bindings.iter().nth(next as usize - 1).unwrap());
        let mut v = lower(plan, b.expr, scope)?;
        let mut buf = vec![0; v.len()];
        let len = k::web_media_literal(b.id as u32, v.as_bytes(), &mut buf).unwrap();
        if len >= 0 {
            let source = text(buf, len);
            props::media_url(&source)?;
            let address = crate::assets::url_for(plan, &source);
            let mut work = vec![0; address.len() * 6 + 2];
            let mut quoted = vec![0; work.len()];
            let size = k::web_media_quote(address.as_bytes(), &mut work, &mut quoted).unwrap();
            v = text(quoted, size);
        } else {
            assert_eq!(len, -3)
        }
        entries.extend([b.id as u32, v.len().try_into().unwrap(), (len >= 0) as u32]);
        values.extend(v.as_bytes());
    }
    let mut buf = vec![0; values.len() + entries.len() * 40 + 10];
    let n = k::web_media_row(enabled, tag, &entries, &values, &mut buf).unwrap();
    crate::image_call("row");
    Ok(text(buf, n))
}
pub(crate) fn runtime(plan: &Plan) -> String {
    let mut buf = vec![0; include_bytes!("media.js").len()];
    let n = k::web_media_runtime(plan.facts.media.enabled(), &mut buf).unwrap();
    text(buf, n)
}
pub(crate) fn wire(plan: &Plan, runtime: String) -> Result<String, String> {
    let mut buf = vec![0; runtime.len() + 256];
    let mut status = [0];
    let n = k::web_media_wire(
        plan.facts.media.enabled(),
        runtime.as_bytes(),
        &mut status,
        &mut buf,
    )
    .unwrap();
    if status[0] != 0 {
        Err(text(buf, n))
    } else {
        Ok(text(buf, n))
    }
}
pub(crate) fn after_patch(head: bool, split: bool, media: bool) -> &'static str {
    let mut buf = [0; 128];
    let n = k::web_media_after_patch(head, split, media, &mut buf).unwrap();
    let hook = std::str::from_utf8(&buf[..n as usize]).unwrap();
    [
        "if(parent===r)routeSplitCommit();",
        "if(parent===r){routeSplitCommit();documentHead();}",
        "if(parent===r){routeSplitCommit();mediaSyncAll();}",
        "if(parent===r){routeSplitCommit();mediaSyncAll();documentHead();}",
        "if(parent===r)mediaSyncAll();",
        "if(parent===r){mediaSyncAll();documentHead();}",
        "",
    ]
    .into_iter()
    .find(|s| *s == hook)
    .unwrap()
}
fn hooks(plan: &Plan, mode: u32) -> (String, bool) {
    let f = &plan.facts;
    let mut buf = vec![0; 256];
    let mut views = [0];
    let n = k::web_media_hooks(
        mode,
        f.worlds.has_live_scale(),
        f.worlds.enabled(),
        f.media.enabled(),
        f.modules.has_views(),
        &mut views,
        &mut buf,
    )
    .unwrap();
    (text(buf, n), views[0] != 0)
}
pub(crate) fn push_adopt_hooks(plan: &Plan, s: &mut String) {
    s.push_str(&hooks(plan, 0).0)
}
pub(crate) fn push_row_hooks(plan: &Plan, row: &mut crate::control_emission::RowHooks) {
    let (s, v) = hooks(plan, 1);
    row.record.push_str(&s);
    row.native_views = v;
}
pub(crate) fn retire_surface_hooks(plan: &Plan) -> String {
    hooks(plan, 2).0
}
