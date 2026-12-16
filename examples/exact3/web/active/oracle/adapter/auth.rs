extern crate active_bindings as k;
use crate::plan::Plan;
use exact_plan::{FetchPartsRange, FetchPartsRow, FetchesRow, StrId};

fn fetches(plan: &exact_plan::Plan) -> Vec<u32> {
    plan.fetches
        .iter()
        .map(|f| k::tag(plan.str(plan.sources[f.source.0 as usize].name)))
        .collect()
}

pub(crate) fn lower(plan: &mut exact_plan::Plan, manifest: &serde_json::Value) {
    let Ok(Some(web)) = contract::web_auth(manifest) else {
        return;
    };
    let sources: Vec<_> = plan
        .sources
        .iter()
        .map(|s| k::tag(plan.str(s.name)))
        .collect();
    let mut bytes = vec![0; web.session.len() + web.sign_in.len() + web.sign_out.len() + 128];
    let mut ends = [0; 16];
    let mut rows = [0; 28];
    let n = k::web_active_auth_lower(
        &sources,
        &fetches(plan),
        plan.fetch_parts.len().try_into().unwrap(),
        0,
        web.session.as_bytes(),
        web.sign_in.as_bytes(),
        web.sign_out.as_bytes(),
        &mut bytes,
        &mut ends,
        &mut rows,
    )
    .unwrap();
    assert!((0..=3).contains(&n));
    let count = rows[0] as usize;
    let mut ids = vec![u32::MAX; count];
    let mut append = [0; 16];
    for (index, value) in plan.strings.iter().enumerate() {
        let loan = &value.as_bytes()[..value.len().min(bytes.len())];
        assert!(k::web_active_auth_resolve(
            index.try_into().unwrap(),
            value.len() as u64,
            loan,
            &bytes,
            &ends[..count],
            &mut ids
        )
        .unwrap());
    }
    let new = k::web_active_auth_commit(
        plan.strings.len().try_into().unwrap(),
        n as u32,
        &mut ids,
        &mut rows,
        &mut append,
    )
    .unwrap();
    for &index in &append[..usize::try_from(new).unwrap()] {
        let i = index as usize;
        let at = if i == 0 { 0 } else { ends[i - 1] as usize };
        plan.strings
            .push(std::str::from_utf8(&bytes[at..ends[i] as usize]).unwrap());
    }
    for row in rows[1..].chunks_exact(9).take(n as usize) {
        if row[6] != 0 {
            plan.fetch_parts.push(FetchPartsRow {
                name: StrId(row[7]),
                value: StrId(row[8]),
            });
        }
        let empty = StrId(row[4]);
        plan.fetches.push(FetchesRow {
            source: exact_plan::SourcesId(row[0]),
            method: StrId(row[1]),
            url: StrId(row[2]),
            origin: StrId(row[3]),
            params: FetchPartsRange {
                start: row[5],
                len: 0,
            },
            headers: FetchPartsRange {
                start: row[5],
                len: row[6],
            },
            body: empty,
            document: empty,
            pointer: empty,
        });
    }
}

pub(crate) fn declared(plan: &Plan) -> bool {
    k::web_active_auth_declared(&fetches(plan)).unwrap()
}
pub(crate) fn refusal(
    plan: &Plan,
    census: &crate::census::Census,
    live: bool,
) -> Option<&'static str> {
    let keeps: Vec<_> = plan.resources.iter().map(|r| r.keep as u8).collect();
    let msg = k::text(|d| {
        k::web_active_auth_refusal(
            declared(plan) as u32,
            plan.router.is_some() as u32,
            census.split_regions as u32,
            census.fragment.is_some() as u32,
            census.embed.is_some() as u32,
            live as u32,
            &keeps,
            d,
        )
    });
    if msg.is_empty() {
        return None;
    }
    // This API borrows static strings. The binding maps K's exact
    // diagnostic bytes to the corresponding static literal.
    Some(k::static_diagnostic(&msg))
}
pub(crate) fn factory(plan: &Plan, f: &FetchesRow, request: String) -> String {
    let name = plan.str(plan.sources[f.source.0 as usize].name);
    k::text(|d| {
        k::web_active_auth_factory(
            declared(plan) as u32,
            name.as_bytes(),
            request.as_bytes(),
            d,
        )
    })
}
pub(crate) fn seen(plan: &Plan, row: &exact_plan::ResourcesRow, decode: String) -> String {
    k::text(|d| {
        k::web_active_auth_seen(
            declared(plan) as u32,
            plan.str(row.source).as_bytes(),
            decode.as_bytes(),
            d,
        )
    })
}
const RAW_REPLY: &str = "/*account.reply.raw*/";
pub(crate) fn reply_fields(plan: &Plan, template: &str) -> Result<String, String> {
    k::render(|d| k::web_active_auth_reply_fields(declared(plan) as u32, template.as_bytes(), d))
        .map_err(|e| k::hook_error(e, RAW_REPLY))
}
#[cfg(test)]
fn account_script(paginated: bool) -> Result<String, String> {
    k::render(|d| k::web_active_account_script(paginated as u32, 0, d, &mut vec![0; d.len()]))
        .map_err(|e| e.to_string())
}
pub(crate) fn runtime(
    plan: &Plan,
    web: Option<&contract::WebAuth>,
    activation: &mut String,
) -> Result<(), String> {
    let rows: Vec<_> = plan
        .resources
        .iter()
        .map(|r| {
            let s = plan.str(r.source);
            k::web_active_auth_row(k::tag(s), plan.fetch_named(s).is_some() as u32).unwrap()
        })
        .collect();
    let gates: Vec<_> = plan.resources.iter().map(|r| r.gate.len).collect();
    let q = crate::resource::quote;
    let issuer = web.map(|w| q(&w.issuer)).unwrap_or_default();
    let session = web.map(|w| q(&w.session)).unwrap_or_default();
    let ids = fetches(plan);
    let app = q(&plan.app_id);
    let mut partial = None;
    let result = k::render(|d| {
        let mut tmp = vec![0; d.len()];
        let mut script = vec![0; d.len()];
        let mut progress = [0];
        let n = k::web_active_auth_runtime(
            web.is_some() as u32,
            (!plan.resource_pages.is_empty()) as u32,
            &gates,
            &rows,
            &ids,
            app.as_bytes(),
            issuer.as_bytes(),
            session.as_bytes(),
            activation.as_bytes(),
            &mut script,
            &mut tmp,
            d,
            &mut progress,
        )?;
        if n < -1 && progress[0] != 0 {
            partial = Some(String::from_utf8(d[..progress[0] as usize].to_vec()).unwrap());
        }
        Ok(n)
    });
    match result {
        Ok(s) => {
            *activation = s;
            Ok(())
        }
        Err(e) => {
            if let Some(s) = partial {
                *activation = s;
            }
            Err(k::text(|d| k::web_active_auth_error(e, d)))
        }
    }
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
