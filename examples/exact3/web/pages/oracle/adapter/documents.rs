#[derive(Default)]
struct Rows {
    drafts: Vec<String>,
}
impl Rows {
    fn append(
        &mut self,
        documents: &mut Vec<(String, String)>,
        url: String,
        tag: u32,
        independent: bool,
    ) {
        let file = text(|dst| k::web_pages_file(documents.len() as u64, dst));
        self.drafts.push(text(|dst| {
            k::web_pages_row(tag, url.as_bytes(), file.as_bytes(), independent, dst)
        }));
        documents.push((url, file));
    }
    fn commit(self, table: &mut Vec<u8>, original: Vec<serde_json::Value>) {
        let existing = serde_json::to_vec(&original).unwrap();
        let (drafts, ends) = pack(self.drafts.iter().map(String::as_str));
        *table = text(|dst| k::web_pages_prepend(&existing, &drafts, &ends, dst)).into_bytes();
    }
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
    let entries = entries
        .as_array()
        .ok_or("web_entries needs an array of URLs")?;
    let original = serde_json::from_slice(table).map_err(|e| e.to_string())?;
    let mut rows = Rows::default();
    for value in entries {
        let url = value.as_str().ok_or("web_entries needs URL strings")?;
        if crate::routes::address(plan, url)? != url {
            return Err(format!("Noncanonical web entry {url}"));
        }
        if known.insert(url)? {
            rows.append(documents, url.into(), 2, false);
        }
    }
    rows.commit(table, original);
    Ok(())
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
    let (data, ends) = pack(targets.iter().map(String::as_str));
    let mut ids = vec![0; targets.len()];
    let mut tmp = ids.clone();
    let n = k::web_pages_enumerate(&data, &ends, &mut ids, &mut tmp).unwrap();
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
    let original = serde_json::from_slice(table)
        .map_err(|e| format!("Read the route table before publishing heads: {e}"))?;
    let independent = query_independent(plan);
    let mut rows = Rows::default();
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
                    Ok(true) => rows.append(documents, url, 3, independent),
                    Ok(false) => (),
                    Err(e) => error = Some(e),
                }
            }
            -2 => return Err(error.unwrap()),
            _ => panic!("invalid cold document completion {op}"),
        }
    }
    rows.commit(table, original);
    Ok(())
}
pub(crate) fn apply_statuses(
    files: &mut std::collections::BTreeMap<String, Vec<u8>>,
    mut statuses: std::collections::BTreeMap<String, u16>,
) -> Result<std::collections::BTreeMap<String, u16>, String> {
    if k::web_pages_statuses(files.contains_key("routes.json"), false, false, 0).unwrap() == -2
        || statuses.is_empty()
    {
        return Ok(statuses);
    }
    let table = files.get_mut("routes.json").unwrap();
    let mut json: serde_json::Value = serde_json::from_slice(table).map_err(|e| e.to_string())?;
    if let Some(rows) = json.as_array_mut() {
        let flags: Vec<_> = rows
            .iter()
            .map(|r| {
                u8::from(r["document"].is_string()) | (u8::from(r.get("redirect").is_some()) << 1)
            })
            .collect();
        let (bytes, ends) = pack(
            rows.iter()
                .map(|r| r["document"].as_str().unwrap_or(""))
                .chain(statuses.keys().map(String::as_str)),
        );
        let mut ids = vec![0; rows.len() + 1];
        let values: Vec<_> = statuses.values().copied().collect();
        assert_eq!(
            k::web_pages_status_map(&bytes, &ends, &flags, &mut ids).unwrap(),
            0
        );
        for (row, &id) in rows.iter_mut().zip(&ids) {
            if id != 0 {
                row["status"] = serde_json::json!(values[(id - 1) as usize]);
            }
        }
        let id = ids[rows.len()];
        if id != 0 {
            rows.push(serde_json::json!({"notfound":true,"document":"404.html","status":values[(id-1) as usize]}));
        }
    }
    *table = serde_json::to_vec(&json).unwrap();
    statuses.clear();
    Ok(statuses)
}
