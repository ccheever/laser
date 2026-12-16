use std::collections::{BTreeMap, BTreeSet};
fn literal(plan: &crate::plan::Plan<'_>, site: usize) -> String {
    crate::projection::props::literal(plan, site, exact_kernel_style::PropId::SemanticTag)
        .as_deref()
        .unwrap_or_default()
        .to_owned()
}
pub(crate) fn push_surface_attr(
    plan: &crate::plan::Plan<'_>,
    site: usize,
    attrs: &mut Vec<String>,
) {
    let mut dst = [0; 64];
    let n = surfaces::web_push_surface_attr(super::probe_bytes(&literal(plan, site)), &mut dst).unwrap();
    if n != 0 {
        attrs.push(String::from_utf8(dst[..usize::try_from(n).unwrap()].to_vec()).unwrap());
    }
}
pub(crate) fn plan_uses_sdui(plan: &crate::plan::Plan<'_>) -> bool {
    let (mut store, mut rows) = (Vec::new(), Vec::new());
    let submit = |store: &[u8], rows: &[u32], headers: u32| {
        match surfaces::web_plan_uses_sdui(store, rows, headers).unwrap() {
            0 => false,
            1 => true,
            status => panic!("unexpected status {status}"),
        }
    };
    let mut headers = 0;
    for fetch in plan.fetches.iter() {
        for (k, v) in plan.fetch_parts(fetch.headers) {
            super::span(&mut store, &mut rows, super::probe_bytes(k));
            super::span(&mut store, &mut rows, super::probe_bytes(v));
            headers += 1;
            if rows.len() >= 4096 {
                if submit(&store, &rows, headers) { return true; }
                store.clear();
                rows.clear();
                headers = 0;
            }
        }
    }
    for i in 0..plan.nodes.len() {
        super::span(&mut store, &mut rows, super::probe_bytes(&literal(plan, i)));
        if rows.len() >= 4096 {
            if submit(&store, &rows, headers) { return true; }
            store.clear();
            rows.clear();
            headers = 0;
        }
    }
    submit(&store, &rows, headers)
}

pub(crate) fn rewrite_dynamic_styles_to_cssom(source: &str) -> String {
    if source.len() > LIMIT - 64 {
        return css_windows(source, 1 << 20);
    }
    let mut cap = source.len() + 64;
    loop {
        let mut buf = vec![0; cap];
        let n = surfaces::web_rewrite_dynamic_styles_to_cssom(source.as_bytes(), &mut buf).unwrap();
        if n == -1 {
            if cap == LIMIT {
                return css_windows(source, 1 << 20);
            }
            cap = grow(cap);
            continue;
        }
        buf.truncate(n.try_into().unwrap());
        return String::from_utf8(buf).unwrap();
    }
}

// Each ABI slice has its own u32 length. A large opaque file needs
// storage in the draft, but does not need five equally large workspaces.
const LIMIT: usize = u32::MAX as usize;
pub(crate) fn grow(capacity: usize) -> usize {
    capacity.saturating_mul(2).min(LIMIT)
}

pub(crate) fn attach(
    document_files: &BTreeSet<String>,
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), String> {
    let (mut store, mut rows) = (Vec::new(), Vec::new());
    let (mut docs, mut paths) = (Vec::new(), Vec::new());
    for doc in document_files {
        super::span(&mut docs, &mut paths, doc.as_bytes());
    }
    let mode = |path: &str| surfaces::web_surfaces_payload(path.as_bytes(), &docs, &paths).unwrap();
    for (path, data) in files.iter() {
        super::span(&mut store, &mut rows, path.as_bytes());
        let bytes: &[u8] = match mode(path) {
            0 | 2 => &[],
            1 => data,
            status => return Err(format!("payload status {status}")),
        };
        super::span(&mut store, &mut rows, bytes);
    }
    for doc in document_files {
        super::span(&mut store, &mut rows, doc.as_bytes());
    }
    let mut cap = store.len().clamp(32768, 1 << 20);
    let mut heap_cap = store.len().saturating_add(3 * cap).min(LIMIT);
    let count = files.len().try_into().unwrap();
    loop {
        let mut heap = vec![0; heap_cap];
        let mut table = vec![0; 4 * (files.len() + 9)];
        let mut changes = vec![0; 8 * (files.len() + 9)];
        let mut next = vec![0; changes.len()];
        let mut spans = vec![0; (cap / 4).max(2 * files.len())];
        let n = surfaces::web_surfaces_attach(
            &store,
            &rows,
            count,
            &mut heap,
            &mut table,
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut vec![0; cap],
            &mut spans,
            &mut changes,
            &mut next,
        )
        .map_err(|e| format!("{e:?}"))?;
        if n == -1 {
            if heap_cap == LIMIT && cap == LIMIT {
                return Err("capacity".into());
            }
            heap_cap = grow(heap_cap);
            cap = grow(cap);
            continue;
        }
        if n < 0 {
            return Err(format!("unexpected attachment status {n}"));
        }
        drop(store);
        let take = |row: &[u32]| heap[row[0] as usize..row[0] as usize + row[1] as usize].to_vec();
        *files = table[..4 * n as usize]
            .chunks_exact(4)
            .map(|row| {
                let path = String::from_utf8(take(row)).unwrap();
                let bytes = match mode(&path) {
                    0 => files.remove(&path).unwrap(),
                    1 | 2 => take(&row[2..]),
                    status => panic!("payload status {status}"),
                };
                (path, bytes)
            })
            .collect();
        return Ok(());
    }
}

fn css_windows(source: &str, window: usize) -> String {
    let bytes = source.as_bytes();
    let extra = surfaces::web_surfaces_css_lookahead().unwrap() as usize;
    let mut state = [0];
    let mut result = Vec::new();
    let mut buf = vec![0; window + extra];
    for scan in [1, 0] {
        for start in (0..bytes.len()).step_by(window) {
            let count = window.min(bytes.len() - start);
            let input = &bytes[start..bytes.len().min(start + count + extra)];
            loop {
                let n = surfaces::web_surfaces_css_part(input, count as u32, scan, &mut state, &mut buf).unwrap();
                if n == -1 {
                    buf.resize(grow(buf.len()), 0);
                    continue;
                }
                result.extend_from_slice(&buf[..usize::try_from(n).unwrap()]);
                break;
            }
        }
    }
    String::from_utf8(result).unwrap()
}
