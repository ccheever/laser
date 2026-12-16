fn append_document(documents: &mut Vec<(String, String)>, url: String) {
    let file = text(|dst| k::web_pages_file(documents.len() as u64, dst));
    documents.push((url, file));
}

fn publish_documents(
    table: &mut Vec<u8>,
    existing: Vec<u8>,
    documents: &[(String, String)],
    first: usize,
    cold: bool,
    independent: bool,
) -> Result<(), String> {
    *table = crate::pages_bridge::prepend(
        existing,
        &documents[first..],
        first,
        cold,
        independent,
        16 << 20,
    );
    Ok(())
}

pub(crate) fn entry_documents(
    plan: &Plan,
    entries: Option<&serde_json::Value>,
    documents: &mut Vec<(String, String)>,
    table: &mut Vec<u8>,
    known: &mut KnownUrls,
) -> Result<(), String> {
    let Some(entries) = entries else {
        return Ok(());
    };
    // Preserve the original order of the array, table and element errors.
    let Some(rows) = entries.as_array() else {
        return Err("web_entries needs an array of URLs".into());
    };
    let original = route_array(table)?;
    let first = documents.len();
    let mut admit = |url: &str| -> Result<(), String> {
        if crate::routes::address(plan, url)? != url {
            return Err(format!("Noncanonical web entry {url}"));
        }
        if known.insert(url)? {
            append_document(documents, url.into());
        }
        Ok(())
    };
    for batch in rows.chunks(1024) {
        let raw = serde_json::to_vec(batch).map_err(|e| e.to_string())?;
        if raw.len() > crate::pages_bridge::MAX / 8 {
            for value in batch {
                admit(value.as_str().ok_or("web_entries needs URL strings")?)?;
            }
            continue;
        }
        let mut ends = vec![0; batch.len()];
        let mut decoded = vec![0; raw.len()];
        let n = k::web_pages_entries(&raw, &mut ends, &mut decoded).unwrap();
        let mut start = 0;
        for &end in &ends[..usize::try_from(n).unwrap()] {
            if end == u32::MAX {
                return Err("web_entries needs URL strings".into());
            }
            admit(std::str::from_utf8(&decoded[start..end as usize]).unwrap())?;
            start = end as usize;
        }
    }
    publish_documents(table, original, documents, first, false, false)
}

fn boot_targets(plan: &Plan, url: &str) -> Result<Vec<String>, String> {
    let runner = plan.boot(url).map_err(|d| d.message)?;
    let mut pending = runner.roots();
    let mut targets = vec![];
    while let Some(id) = pending.pop() {
        if runner.inactive(id) {
            continue;
        }
        let node = runner
            .view_node(id)
            .ok_or("A cold document lost its node")?;
        pending.extend(node.child_nodes().map(|n| n.id));
        if let Some(href) = node.props.str(PropId::Href) {
            let n = k::web_pages_cold(href.as_bytes()).unwrap();
            if n > 0 {
                targets.push(crate::routes::href(plan, &href[..n as usize])?);
            }
        }
    }
    let (data, ends) = crate::pages_bridge::keys(targets.iter().map(String::as_str));
    let mut ids = vec![0; targets.len()];
    let n = k::web_pages_enumerate(&data, &ends, &mut ids).unwrap();
    Ok(ids[..usize::try_from(n).unwrap()]
        .iter()
        .map(|&i| std::mem::take(&mut targets[i as usize]))
        .collect())
}

pub(crate) fn cold_documents(
    plan: &Plan,
    documents: &mut Vec<(String, String)>,
    table: &mut Vec<u8>,
    known: &mut KnownUrls,
) -> Result<(), String> {
    match k::web_pages_populate(enabled(plan), known.state[0], known.state[1]).unwrap() {
        0 => return Ok(()),
        -1 => return Err(known.overflow()),
        1 => (),
        _ => unreachable!(),
    }
    let original = route_array(table)
        .map_err(|e| format!("Read the route table before publishing heads: {e}"))?;
    let independent = query_independent(plan);
    let first = documents.len();
    let mut state = [0; 5];
    let mut targets: Vec<String> = vec![];
    let mut error = None;
    loop {
        let serial = state[4];
        let op = k::web_pages_frontier(
            &mut state,
            serial,
            documents.len().try_into().unwrap(),
            targets.len().try_into().unwrap(),
            error.is_some(),
        )
        .unwrap();
        match op {
            0 => break,
            1 => match boot_targets(plan, &documents[state[1] as usize].0) {
                Ok(batch) => targets = batch,
                Err(e) => error = Some(e),
            },
            2 => {
                let url = std::mem::take(&mut targets[state[2] as usize]);
                match known.insert(&url) {
                    Ok(true) => append_document(documents, url),
                    Ok(false) => (),
                    Err(e) => error = Some(e),
                }
            }
            -2 => return Err(error.unwrap()),
            _ => panic!("invalid cold document completion {op}"),
        }
    }
    publish_documents(table, original, documents, first, true, independent)
}
fn route_array(raw: &[u8]) -> Result<Vec<u8>, String> {
    if raw.len() > crate::pages_bridge::MAX / 8 {
        let rows: Vec<serde_json::Value> =
            serde_json::from_slice(raw).map_err(|e| e.to_string())?;
        return serde_json::to_vec(&rows).map_err(|e| e.to_string());
    }
    let mut tape = vec![0; raw.len()];
    let mut dst = vec![0; raw.len().max(128)];
    loop {
        match k::web_pages_routes(raw, &mut tape, &mut dst).unwrap() {
            -1 => dst.resize(crate::pages_bridge::grow(dst.len()), 0),
            -3 => {
                // serde's type visitor supplies the non-array error wording.
                return Err(serde_json::from_slice::<Vec<serde::de::IgnoredAny>>(raw)
                    .unwrap_err()
                    .to_string());
            }
            n if n < 0 => return Err(json_error(raw)),
            n => {
                dst.truncate(n as usize);
                return Ok(dst);
            }
        }
    }
}

fn json_error(raw: &[u8]) -> String {
    text(|dst| k::web_pages_json_error(raw, dst))
}

pub(crate) fn apply_statuses(
    files: &mut crate::pages_files::Files,
    statuses: std::collections::BTreeMap<String, u16>,
) -> Result<std::collections::BTreeMap<String, u16>, String> {
    use crate::pages_bridge::{wide_statuses, MAX};
    let keys = pack(statuses.keys().map(String::as_str));
    if let Some(raw) = files.get_mut("routes.json") {
        if !statuses.is_empty() && (keys.is_none() || raw.len() > MAX / 16) {
            *raw = wide_statuses(raw, &statuses, 65536)?;
            return Ok(Default::default());
        }
    }
    // Only this file participates in the operation. Never serialize
    // unrelated binary assets or narrow their combined byte count.
    let selection = files
        .get("routes.json")
        .filter(|_| !statuses.is_empty())
        .map(|raw| ("routes.json".to_string(), raw.clone()))
        .into_iter()
        .collect();
    let flat = crate::pages_files::flat(&selection);
    let (keys, ends) = keys.unwrap_or_else(|| (vec![], vec![0]));
    let values: Vec<u32> = statuses.values().map(|&v| v.into()).collect();
    let mut size = 512;
    loop {
        let mut dst = vec![0; flat.len().saturating_add(size).min(MAX)];
        let mut tape = vec![0; size];
        let mut draft = vec![0; size];
        let mut canonical = vec![0; size];
        let n = k::web_pages_apply(
            &flat,
            &keys,
            &ends,
            &values,
            &mut tape,
            &mut draft,
            &mut canonical,
            &mut dst,
        )
        .unwrap();
        match n {
            0 => return Ok(statuses),
            -1 => size = crate::pages_bridge::grow(size),
            -2 => return Err(json_error(&files["routes.json"])),
            n if n > 0 => {
                files.extend(crate::pages_files::unflat(&dst[..n as usize]));
                return Ok(Default::default());
            }
            _ => return Err("invalid publication storage".into()),
        }
    }
}
