use crate::pages_bridge::{k, keys, pack, text};
use crate::plan::Plan;
use exact_diag::Diagnostic;
use exact_plan::{RenderPolicy, RoutesRow};
use web_pages_k::records::ffi::web_records_diagnostic;

pub(crate) fn valid_root(root: &str) -> bool {
    k::web_pages_valid_root(root.as_bytes()).unwrap()
}

pub(crate) fn literal_escape_redirect_row(pattern: &str, document: &str) -> serde_json::Value {
    crate::pages_bridge::row(1, pattern, document, false)
}

pub(crate) fn parse_exact_paths(manifest: &serde_json::Value) -> Result<bool, Box<Diagnostic>> {
    let host = manifest.get("web_host");
    match k::web_pages_host(
        host.is_some(),
        host.and_then(|h| h.as_str()).unwrap_or("").as_bytes(),
    )
    .unwrap()
    {
        0 => Ok(false),
        1 => Ok(true),
        -3 => Err(issue(0, "", "", "", 0).into()),
        _ => unreachable!(),
    }
}

pub(crate) fn is_scalar_session(plan: &Plan) -> bool {
    let owned: Vec<_> = plan
        .slots
        .iter()
        .map(|s| u8::from(s.owner.is_some() || s.persist))
        .collect();
    k::web_pages_scalar(
        plan.router.is_some(),
        has_static_pages(plan),
        !plan.handlers.is_empty(),
        !plan.resources.is_empty(),
        !plan.mutations.is_empty(),
        !plan.timers.is_empty(),
        crate::admission::clock::enabled(plan),
        !crate::resource::slots(plan).is_empty(),
        &owned,
    )
    .unwrap()
}

pub(crate) fn live_route_arms(
    plan: &Plan,
    runner: &exact_core_engine::DevStyleSnapshot,
    live: bool,
    dev: bool,
) -> Option<std::collections::BTreeMap<u32, usize>> {
    let writes = plan
        .router
        .is_some_and(|s| crate::active::writable(plan).contains(&s.0));
    let nav = plan
        .handlers
        .iter()
        .any(|h| h.event == exact_plan::EventKind::Navigate);
    k::web_pages_arms(live, dev, writes, nav, has_static_pages(plan))
        .unwrap()
        .then(|| crate::regions::selection(plan, runner))
}

pub(crate) fn project_node_markup(
    plan: &Plan,
    site: usize,
    settled: &str,
    live: bool,
    rows: Option<&crate::markup::row::Bake>,
) -> Result<Option<crate::markup::Content>, Box<Diagnostic>> {
    let deferred = rows.and_then(|r| r.deferred_refusal(site));
    match k::web_pages_markup(
        true,
        plan.facts.replies.sites.contains(&site),
        live,
        plan.facts.development,
        deferred.is_some(),
        false,
    )
    .unwrap()
    {
        0 => return Ok(None),
        1 => crate::markup::settled_content(plan, site, settled),
        2 => crate::markup::content(plan, site),
        3 => return Err(Box::new(deferred.unwrap().clone())),
        _ => unreachable!(),
    }
    .map_err(|e| crate::projection::unsupported(e).into())
}

pub(crate) fn live_node_markup(
    plan: &Plan,
    id: usize,
    census: &mut crate::census::Census,
) -> Result<Option<crate::markup::Content>, String> {
    let decide = |failed, deferred| {
        k::web_pages_markup(
            false,
            plan.facts.replies.sites.contains(&id),
            true,
            census.development,
            deferred,
            failed,
        )
        .unwrap()
    };
    if decide(false, false) == 0 {
        return Ok(None);
    }
    let content = crate::markup::content(plan, id);
    let pending = census
        .row_markup
        .as_ref()
        .and_then(|r| r.deferred_refusal(id));
    match decide(content.is_err(), pending.is_some()) {
        0 => Ok(None),
        2 | 5 => content,
        4 => {
            census.refuse(format!("node:{id}"), pending.unwrap().message.clone());
            Ok(None)
        }
        _ => unreachable!(),
    }
}

pub(crate) fn is_static_pages_route(plan: &Plan, route: &RoutesRow) -> bool {
    k::web_pages_static(
        route.render == RenderPolicy::Build,
        plan.str(route.pages).as_bytes(),
    )
    .unwrap()
}

pub(crate) fn has_static_pages(plan: &Plan) -> bool {
    let flags: Vec<_> = plan
        .routes
        .iter()
        .map(|r| u8::from(is_static_pages_route(plan, r)))
        .collect();
    k::web_pages_any(&flags).unwrap()
}

pub(crate) fn expand_route_documents(
    plan: &Plan,
    route: &RoutesRow,
) -> Result<Vec<(String, String)>, Box<Diagnostic>> {
    let pattern = plan.str(route.pattern);
    let data = plan.bytes(route.pages_args);
    let mut spans = vec![0; data.len().saturating_sub(5) / 5];
    let n = k::web_pages_segments(plan.str(route.pages).as_bytes(), data, &mut spans).unwrap();
    if n == -2 || n == 0 {
        return Ok(Vec::new());
    }
    let n = usize::try_from(n).unwrap();
    let mut docs = Vec::with_capacity(n);
    let table = route_bytes(plan.route_table());
    for &span in &spans[..n] {
        let start = span as u32 as usize;
        let value = std::str::from_utf8(&data[start..start + (span >> 32) as usize]).unwrap();
        let path = match &table {
            Some(table)
                if value.len().saturating_add(plan.str(route.name).len())
                    < crate::pages_bridge::MAX / 16 =>
            {
                crate::pages_bridge::path(table, plan.str(route.name), value)
            }
            // The route owner takes one JSON request. If its input alone
            // exceeds a slice, pass the original typed table to that owner.
            _ => plan
                .route_table()
                .path(plan.str(route.name), &[value])
                .map_err(|e| e.message),
        }
        .map_err(|e| issue(1, value, pattern, &e, 0))?;
        let url = crate::pages_bridge::canonical(&path);
        let file = text(|dst| k::web_static_pages_read(url.as_bytes(), dst));
        docs.push((url, file));
    }
    Ok(docs)
}

pub(crate) fn push_static_documents(
    plan: &Plan,
    route: &RoutesRow,
    docs: &mut Vec<(String, String)>,
    mut rows: Option<&mut Vec<serde_json::Value>>,
) -> Result<(), Box<Diagnostic>> {
    let candidates = expand_route_documents(plan, route)?;
    let (bytes, ends) = keys(
        docs.iter()
            .chain(&candidates)
            .map(|(_, file)| file.as_str()),
    );
    let count =
        usize::try_from(k::web_pages_push(&bytes, &ends, docs.len().try_into().unwrap()).unwrap())
            .unwrap();
    for (i, (url, file)) in candidates.into_iter().enumerate() {
        if i == count {
            return Err(issue(2, &url, "", "", 0).into());
        }
        if let Some(rows) = rows.as_deref_mut() {
            rows.push(crate::pages_bridge::row(0, &url, &file, false));
        }
        docs.push((url, file));
    }
    Ok(())
}

pub(crate) fn enumerated_urls(plan: &Plan) -> Result<Vec<String>, Box<Diagnostic>> {
    let mut urls = Vec::new();
    for r in plan
        .routes
        .iter()
        .filter(|r| is_static_pages_route(plan, r))
    {
        urls.extend(
            expand_route_documents(plan, r)?
                .into_iter()
                .map(|(url, _)| url),
        );
    }
    let (bytes, ends) = keys(urls.iter().map(String::as_str));
    let mut ids = vec![0; urls.len()];
    let n = usize::try_from(k::web_pages_enumerate(&bytes, &ends, &mut ids).unwrap()).unwrap();
    Ok(ids[..n]
        .iter()
        .map(|&i| std::mem::take(&mut urls[i as usize]))
        .collect())
}

pub(crate) fn check_url_continuity(
    plan: &Plan,
    previous: &[String],
    current: &[String],
) -> Result<(), Box<Diagnostic>> {
    let literal = plan
        .routes
        .iter()
        .filter(|r| k::web_pages_literal(r.notfound, plan.str(r.pattern).as_bytes()).unwrap());
    let old: Vec<_> = previous
        .iter()
        .map(|u| crate::pages_bridge::canonical(u))
        .collect();
    let literals: Vec<_> = literal
        .clone()
        .map(|r| crate::pages_bridge::canonical(plan.str(r.pattern)))
        .collect();
    let patterns: Vec<_> = plan
        .redirects
        .iter()
        .map(|r| crate::pages_bridge::canonical(plan.str(r.from_pattern)))
        .collect();
    let lost = crate::pages_bridge::lost(&old, current, &literals, &patterns, None);
    let n = lost.len();
    if n == 0 {
        return Ok(());
    }
    let first = &old[lost[0] as usize];
    let target = literal
        .into_iter()
        .next()
        .map(|r| plan.str(r.name))
        .unwrap_or("home");
    Err(issue(3, first, target, "", n as u32).into())
}

pub(crate) fn refuse_external_pages(pattern: &str, message: &str, fix: &str) -> Box<Diagnostic> {
    issue(4, pattern, message, fix, 0).into()
}

// Pass neutral fields, including absence vs an empty domain, to K.
// The K route owner consumes the resulting table through route_run.
fn route_bytes(table: &exact_route::Table) -> Option<Vec<u8>> {
    let mut strings = Vec::new();
    let mut rows = Vec::new();
    for r in &table.routes {
        strings.extend([r.name.as_str(), r.pattern.as_str()]);
        strings.extend(r.allowed_values.iter().flatten().map(String::as_str));
        rows.extend([
            r.parent.map_or(u64::MAX, |p| p as u64),
            r.tab as u64,
            r.notfound as u64,
            r.allowed_values
                .as_ref()
                .map_or(u64::MAX, |v| v.len() as u64),
        ]);
    }
    let total = strings.iter().fold(rows.len().saturating_mul(128), |n, s| {
        n.saturating_add(s.len().saturating_mul(6))
            .saturating_add(4)
    });
    if total > crate::pages_bridge::MAX / 2 {
        return None;
    }
    let (bytes, ends) = pack(strings.into_iter())?;
    Some(text(|dst| k::web_pages_route_table(&bytes, &ends, &rows, dst)).into_bytes())
}

fn issue(reason: u32, a: &str, b: &str, detail: &str, count: u32) -> Diagnostic {
    let mut catalog = [u32::MAX];
    let mut part = |fix| {
        text(|dst| {
            k::web_pages_issue(
                reason,
                a.as_bytes(),
                b.as_bytes(),
                detail.as_bytes(),
                count,
                fix,
                &mut catalog,
                dst,
            )
        })
    };
    let msg = part(false);
    let fix = part(true);
    let raw = crate::pages_records::bytes(|dst| {
        web_records_diagnostic(catalog[0], msg.as_bytes(), fix.as_bytes(), dst)
    });
    crate::pages_records::unpack(&raw)
}
