use crate::diagnostic::{refusal, INPUT, STATIC, URL_CONTINUITY};
use crate::pages_bridge::{k, pack, text};
use crate::plan::Plan;
use exact_diag::Diagnostic;
use exact_plan::{RenderPolicy, RoutesRow};

pub(crate) fn valid_root(root: &str) -> bool {
    k::web_pages_valid_root(root.as_bytes()).unwrap()
}

pub(crate) fn literal_escape_redirect_row(pattern: &str, document: &str) -> serde_json::Value {
    let escaped = text(|dst| k::web_pages_redirect(pattern.as_bytes(), dst));
    serde_json::json!({"pattern":escaped,"document":document,"status":308,"redirect":pattern})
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
        -3 => Err(refusal(
            INPUT,
            "Unknown web_host capability",
            "Set web_host to patterns or exact-path",
        )
        .into()),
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
    let Some(values) = plan.route_static_pages(route) else {
        return Ok(Vec::new());
    };
    let mut docs = Vec::with_capacity(values.len());
    for value in values {
        let path = crate::pages_bridge::path(plan.route_table(), plan.str(route.name), &value)
            .map_err(|e| {
                refusal(
                    INPUT,
                    format!(
                        "Invalid static page segment {value:?} on route {pattern}: {}",
                        e
                    ),
                    "Produce non-empty, non-dot URL segments in `pages=`",
                )
            })?;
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
    let (bytes, ends) = pack(
        docs.iter()
            .chain(&candidates)
            .map(|(_, file)| file.as_str()),
    );
    let mut ids = vec![0; ends.len() - 1];
    let mut tmp = ids.clone();
    let count = usize::try_from(
        k::web_pages_push(
            &bytes,
            &ends,
            docs.len().try_into().unwrap(),
            &mut ids,
            &mut tmp,
        )
        .unwrap(),
    )
    .unwrap();
    for (i, (url, file)) in candidates.into_iter().enumerate() {
        if i == count {
            return Err(refusal(
                INPUT,
                format!("Route {url} repeats an output"),
                "Give each route a unique path",
            )
            .into());
        }
        if let Some(rows) = rows.as_deref_mut() {
            rows.push(serde_json::json!({"url":url,"document":file}));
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
    let (bytes, ends) = pack(urls.iter().map(String::as_str));
    let mut ids = vec![0; urls.len()];
    let mut tmp = ids.clone();
    let n = usize::try_from(k::web_pages_enumerate(&bytes, &ends, &mut ids, &mut tmp).unwrap())
        .unwrap();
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
        .filter(|r| !r.notfound && !plan.str(r.pattern).contains(':'));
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
    let (bytes, ends) = pack(
        old.iter()
            .chain(current)
            .chain(&literals)
            .chain(&patterns)
            .map(String::as_str),
    );
    let mut lost = vec![0; old.len()];
    let n = k::web_pages_continuity(
        &bytes,
        &ends,
        old.len().try_into().unwrap(),
        (ends.len() - 1 - patterns.len()).try_into().unwrap(),
        &mut lost,
    )
    .unwrap();
    if n == 0 {
        return Ok(());
    }
    assert!(n > 0);
    let first = &old[lost[0] as usize];
    let list = if n == 1 {
        format!("`{first}`")
    } else {
        format!("`{first}` (and {} more)", n - 1)
    };
    let target = literal
        .into_iter()
        .next()
        .map(|r| plan.str(r.name))
        .unwrap_or("home");
    Err(refusal(
        URL_CONTINUITY,
        format!("Previously published static URL {list} was removed without a redirect"),
        format!(
            "Restore the removed entry or declare `redirect \"{first}\" -> {target}` in `routes`"
        ),
    )
    .into())
}

pub(crate) fn refuse_external_pages(pattern: &str, message: &str, fix: &str) -> Box<Diagnostic> {
    refusal(
        STATIC,
        text(|dst| k::web_pages_external(pattern.as_bytes(), message.as_bytes(), dst)),
        fix,
    )
    .into()
}
